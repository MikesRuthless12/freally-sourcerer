//! Windows Service Control Manager wiring for `freally-indexd`.
//!
//! - `install()`  — registers `Freally-Indexd` with the SCM.
//! - `uninstall()` — deletes the registration.
//! - `run_as_service()` — invoked by SCM via the registered ImagePath
//!   (`<exe> service`); spins up the dispatcher.
//!
//! - `status()`  — asks the SCM what it knows about the registration.
//!
//! The daemon body itself lives in `freally_indexd::installed`, shared
//! with the launchd agent and the systemd user unit. Only the start /
//! stop conventions are Windows-specific, and those are the two closures
//! this module hands it.

#![cfg(windows)]

use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use windows::Win32::Foundation::{ERROR_SERVICE_DOES_NOT_EXIST, NO_ERROR};
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, CloseServiceHandle, CreateServiceW, DeleteService, ENUM_SERVICE_TYPE,
    OpenSCManagerW, OpenServiceW, QueryServiceStatus, RegisterServiceCtrlHandlerExW, SC_HANDLE,
    SC_MANAGER_ALL_ACCESS, SC_MANAGER_CONNECT, SERVICE_ACCEPT_SHUTDOWN, SERVICE_ACCEPT_STOP,
    SERVICE_ALL_ACCESS, SERVICE_AUTO_START, SERVICE_CONFIG, SERVICE_CONTROL_INTERROGATE,
    SERVICE_CONTROL_SHUTDOWN, SERVICE_CONTROL_STOP, SERVICE_DESCRIPTIONW, SERVICE_ERROR_NORMAL,
    SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATUS,
    SERVICE_STATUS_CURRENT_STATE, SERVICE_STATUS_HANDLE, SERVICE_STOP_PENDING, SERVICE_STOPPED,
    SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS, SetServiceStatus, StartServiceCtrlDispatcherW,
};
use windows::core::PCWSTR;

const SERVICE_NAME: &str = freally_rpc::WINDOWS_SERVICE_NAME;
const SERVICE_DISPLAY_NAME: &str = "Freally Sourcerer Indexer";
const SERVICE_DESCRIPTION: &str =
    "Maintains the Freally Sourcerer realtime file index by subscribing to NTFS USN journals.";

/// Installs the service. Idempotent over the typical failure modes — if a
/// previous run left a registration behind, the user runs `uninstall` first.
pub fn install(binary_override: Option<&str>) -> Result<()> {
    let binary_path = match binary_override {
        Some(p) => PathBuf::from(p),
        None => current_exe()?,
    };
    let binary_path = binary_path
        .to_str()
        .context("service binary path contains non-Unicode characters")?
        .to_string();
    // The account installing it is the one it serves (S-1).
    let owner = freally_rpc::current_user_sid_string()
        .context("could not read this account's SID, which the service is installed for")?;
    let image_path = service_command(&binary_path, &owner);

    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ALL_ACCESS)
            .context("OpenSCManagerW (need elevation? this requires admin / UAC)")?;
        let _scm_guard = ScHandleGuard(scm);

        let name_w = wide_z(SERVICE_NAME);
        let display_w = wide_z(SERVICE_DISPLAY_NAME);
        let path_w = wide_z(&image_path);
        let service = CreateServiceW(
            scm,
            PCWSTR(name_w.as_ptr()),
            PCWSTR(display_w.as_ptr()),
            SERVICE_ALL_ACCESS,
            ENUM_SERVICE_TYPE(SERVICE_WIN32_OWN_PROCESS.0),
            SERVICE_AUTO_START,
            SERVICE_ERROR_NORMAL,
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
        .context("CreateServiceW failed")?;
        let _svc_guard = ScHandleGuard(service);

        let mut desc_w = wide_z(SERVICE_DESCRIPTION);
        let mut desc = SERVICE_DESCRIPTIONW {
            lpDescription: windows::core::PWSTR(desc_w.as_mut_ptr()),
        };
        // SERVICE_CONFIG_DESCRIPTION = 1.
        let _ = ChangeServiceConfig2W(
            service,
            SERVICE_CONFIG(1),
            Some(&mut desc as *mut _ as *mut c_void),
        );
    }

    println!("Installed service `{SERVICE_NAME}` -> `{image_path}` (start type: auto).");
    firewall(&firewall_remove_args());
    if !firewall(&firewall_add_args(&binary_path)) {
        println!("Note: the firewall rule for searching from another PC was not added.");
    }
    Ok(())
}

/// Build 13 (TASK-070): Windows Firewall lets no one reach a service unless a rule says
/// so, and asks no one. This rule lets another PC on the **same private network** reach
/// the indexer; nothing listens until the person turns the server on, so by itself it lets
/// nothing in. Scoped to this program, TCP, the private profile and the local subnet.
const FIREWALL_RULE: &str = "Freally Sourcerer: search from another PC";

fn firewall_add_args(binary: &str) -> Vec<String> {
    vec![
        "advfirewall".into(),
        "firewall".into(),
        "add".into(),
        "rule".into(),
        format!("name={FIREWALL_RULE}"),
        "dir=in".into(),
        "action=allow".into(),
        format!("program={binary}"),
        "protocol=TCP".into(),
        "profile=private".into(),
        "remoteip=LocalSubnet".into(),
        "enable=yes".into(),
    ]
}

fn firewall_remove_args() -> Vec<String> {
    vec![
        "advfirewall".into(),
        "firewall".into(),
        "delete".into(),
        "rule".into(),
        format!("name={FIREWALL_RULE}"),
    ]
}

/// `netsh` with `args`, no window; whether it succeeded.
fn firewall(args: &[String]) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("netsh")
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success())
}

/// What the SCM runs: the `service` subcommand, for the account installing
/// it. Only that account may use the service's pipe (Gemini's review, S-1:
/// the SYSTEM service took orders from every account on the machine).
fn service_command(binary: &str, owner: &str) -> String {
    format!("\"{binary}\" service --owner {owner}")
}

/// Removes the service registration.
pub fn uninstall() -> Result<()> {
    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ALL_ACCESS)
            .context("OpenSCManagerW (need elevation?)")?;
        let _scm_guard = ScHandleGuard(scm);
        let name_w = wide_z(SERVICE_NAME);
        let service = match OpenServiceW(scm, PCWSTR(name_w.as_ptr()), SERVICE_ALL_ACCESS) {
            Ok(s) => s,
            Err(e) if e.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => {
                println!("Service `{SERVICE_NAME}` is not installed; nothing to do.");
                return Ok(());
            }
            Err(e) => return Err(e).context("OpenServiceW failed"),
        };
        let _svc_guard = ScHandleGuard(service);
        DeleteService(service).context("DeleteService failed")?;
    }
    // Its own rule goes with it (TASK-070).
    firewall(&firewall_remove_args());
    println!("Uninstalled service `{SERVICE_NAME}`.");
    Ok(())
}

/// Entry point invoked when SCM starts our process. Hands control to
/// `StartServiceCtrlDispatcherW` which calls back into `service_main`.
pub fn run_as_service(owner: Option<String>) -> Result<()> {
    if let Some(owner) = owner {
        freally_indexd::installed::serve_owner(owner);
    }
    let mut name_w = wide_z(SERVICE_NAME);
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: windows::core::PWSTR(name_w.as_mut_ptr()),
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW::default(),
    ];
    unsafe {
        StartServiceCtrlDispatcherW(table.as_ptr())
            .context("StartServiceCtrlDispatcherW failed")?;
    }
    Ok(())
}

static SERVICE_HANDLE: OnceLock<usize> = OnceLock::new();
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut windows::core::PWSTR) {
    let name_w = wide_z(SERVICE_NAME);
    // SAFETY: SCM holds the contract that this function is invoked exactly
    // once per service start, so the static handle is uncontested. Pointer
    // arguments are SCM-owned for the lifetime of this call.
    let h = match unsafe {
        RegisterServiceCtrlHandlerExW(PCWSTR(name_w.as_ptr()), Some(service_ctrl_handler), None)
    } {
        Ok(h) => h,
        Err(_) => return,
    };

    SERVICE_HANDLE.set(h.0 as usize).ok();

    // Initialize logging to a file under PROGRAMDATA — service runs as
    // SYSTEM and has no stderr to inherit. Errors here would otherwise
    // be invisible during dev.
    init_service_logging();

    set_state(SERVICE_START_PENDING, 0, 30_000);

    // Run the daemon body on a fresh tokio runtime. The runtime is
    // owned by this thread for the service's lifetime; STOP signals
    // from SCM flip `STOP_REQUESTED`, which `scm_stop` below polls.
    let runtime_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                tracing::error!(error = %e, "service: failed to build tokio runtime");
                return;
            }
        };
        rt.block_on(async {
            let ready = || {
                // SCM expects this transition promptly after start; the
                // shared body calls it once the RPC endpoint is bound.
                set_state(
                    SERVICE_RUNNING,
                    SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN,
                    0,
                );
            };
            if let Err(e) = freally_indexd::installed::run(ready, scm_stop()).await {
                tracing::error!(error = %e, "service: daemon body returned error");
            }
        });
    }));
    if let Err(_panic) = runtime_result {
        tracing::error!("service: daemon panicked");
    }

    set_state(SERVICE_STOP_PENDING, 0, 5000);
    set_state(SERVICE_STOPPED, 0, 0);
}

fn init_service_logging() {
    // PROGRAMDATA\Freally\logs\indexd-service.log. The service runs
    // as Local System and has no stderr to inherit, so this is the
    // only place errors show up during dev. `Mutex<File>` impls
    // `MakeWriter` cleanly (tracing-subscriber blanket impl), one
    // shared file handle, no per-event reopen.
    let mut log_dir = std::env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    log_dir.push("Freally");
    log_dir.push("logs");
    let _ = std::fs::create_dir_all(&log_dir);
    let log_path = log_dir.join("indexd-service.log");
    let file = match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        Ok(f) => f,
        Err(_) => return,
    };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_writer(std::sync::Mutex::new(file))
        .with_ansi(false)
        .try_init();
    tracing::info!(
        log = %log_path.display(),
        "freally-indexd service starting"
    );
}

/// Resolves when SCM asks the service to stop.
///
/// SCM delivers `SERVICE_CONTROL_STOP` on its own thread, into a handler
/// that may not block, so it can only flip an atomic. Polling that atomic
/// is what turns it back into something the shared daemon body can await
/// alongside its accept loop.
async fn scm_stop() {
    while !STOP_REQUESTED.load(Ordering::SeqCst) {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    tracing::info!("service: stop requested by SCM");
}

/// What the SCM knows about the registration, if anything.
///
/// Registered and *running* are different facts: a service can be
/// installed, set to auto-start, and stopped because its last start
/// failed. Printing only "installed" would hide exactly that case.
pub fn status() -> Result<()> {
    let scm = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .context("OpenSCManagerW")?;
    let _scm_guard = ScHandleGuard(scm);
    let name_w = wide_z(SERVICE_NAME);
    let svc = unsafe { OpenServiceW(scm, PCWSTR(name_w.as_ptr()), SERVICE_QUERY_STATUS) };
    let svc = match svc {
        Ok(h) => h,
        Err(e) if e.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => {
            println!("freally-indexd: not installed (no `{SERVICE_NAME}` service).");
            return Ok(());
        }
        Err(e) => return Err(e).context("OpenServiceW"),
    };
    let _svc_guard = ScHandleGuard(svc);
    println!("freally-indexd: installed as service `{SERVICE_NAME}`.");

    let mut status = SERVICE_STATUS::default();
    unsafe { QueryServiceStatus(svc, &mut status) }.context("QueryServiceStatus")?;
    let state = match status.dwCurrentState {
        SERVICE_RUNNING => "running",
        SERVICE_STOPPED => "stopped",
        SERVICE_START_PENDING => "start pending",
        SERVICE_STOP_PENDING => "stop pending",
        _ => "other",
    };
    println!("  SCM reports: {state}");
    Ok(())
}

unsafe extern "system" fn service_ctrl_handler(
    control: u32,
    _event_type: u32,
    _event_data: *mut c_void,
    _context: *mut c_void,
) -> u32 {
    match control {
        SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
            STOP_REQUESTED.store(true, Ordering::SeqCst);
            set_state(SERVICE_STOP_PENDING, 0, 1500);
            NO_ERROR.0
        }
        SERVICE_CONTROL_INTERROGATE => NO_ERROR.0,
        _ => NO_ERROR.0,
    }
}

// SAFETY: `service_main` is called exactly once by SCM during a service
// start; sharing across threads doesn't apply because SCM serializes the
// call.

fn set_state(state: SERVICE_STATUS_CURRENT_STATE, accepts: u32, wait_hint_ms: u32) {
    let Some(raw) = SERVICE_HANDLE.get().copied() else {
        return;
    };
    let handle = SERVICE_STATUS_HANDLE(raw as *mut c_void);
    let status = SERVICE_STATUS {
        dwServiceType: ENUM_SERVICE_TYPE(SERVICE_WIN32_OWN_PROCESS.0),
        dwCurrentState: state,
        dwControlsAccepted: accepts,
        dwWin32ExitCode: NO_ERROR.0,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: 0,
        dwWaitHint: wait_hint_ms,
    };
    let _ = unsafe { SetServiceStatus(handle, &status) };
}

struct ScHandleGuard(SC_HANDLE);

impl Drop for ScHandleGuard {
    fn drop(&mut self) {
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

fn current_exe() -> Result<PathBuf> {
    std::env::current_exe().context("std::env::current_exe")
}

fn wide_z(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-1 (Gemini, 2026-12-01): the service is installed for the account
    /// that installs it, and the SCM hands that account to it.
    #[test]
    fn the_service_runs_for_the_account_that_installed_it() {
        assert_eq!(
            service_command(r"C:\Freally\freally-indexd.exe", "S-1-5-21-1-2-3-1001"),
            r#""C:\Freally\freally-indexd.exe" service --owner S-1-5-21-1-2-3-1001"#
        );
    }

    /// Build 13 (TASK-070): the rule lets in only this program, over TCP, from the local
    /// subnet on a private network; and the rule removed is the one added.
    #[test]
    fn the_firewall_rule_is_this_program_on_the_private_network_alone() {
        let add = firewall_add_args(r"C:\Freally\freally-indexd.exe");
        for want in [
            "dir=in",
            "action=allow",
            r"program=C:\Freally\freally-indexd.exe",
            "protocol=TCP",
            "profile=private",
            "remoteip=LocalSubnet",
        ] {
            assert!(add.iter().any(|a| a == want), "missing {want}: {add:?}");
        }
        assert!(
            !add.iter()
                .any(|a| a.contains("public") || a.contains("domain") || a == "remoteip=any")
        );
        let name = |args: &[String]| args.iter().find(|a| a.starts_with("name=")).cloned();
        assert_eq!(name(&add), name(&firewall_remove_args()));
    }
}
