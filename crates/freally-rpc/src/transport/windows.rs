//! Named-pipe transport on Windows.
//!
//! The pipe is created with a SECURITY_DESCRIPTOR that grants
//! `GENERIC_READ | GENERIC_WRITE` only to the current user's SID and
//! `GENERIC_ALL` to the system account. No `Everyone`, no `Authenticated
//! Users`. Combined with the per-user pipe name (SID-tagged in
//! `path::default_pipe_name`), this prevents any other user on the
//! system from connecting. A client checks who serves the pipe it
//! reached before it trusts a word of it (`check_server`).

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::core::{PCWSTR, PWSTR};

use crate::error::{RpcError, RpcResult};

/// Create a NamedPipeServer instance with a DACL that admits only the
/// current user (and SYSTEM). Subsequent calls to `create` re-use the
/// same security descriptor for additional pipe instances.
pub fn listen(pipe_name: &str) -> RpcResult<NamedPipeServer> {
    listen_with_sddl(pipe_name, None)
}

/// Create one additional pipe-instance with the same DACL. Used by the
/// server's accept loop to keep at least one pending instance available
/// while previous ones service connections.
pub fn create_next_instance(pipe_name: &str) -> RpcResult<NamedPipeServer> {
    create_next_instance_with_sddl(pipe_name, None)
}

/// `listen` variant that lets the caller pin the DACL (used by the
/// Windows service so logged-in users can connect to the elevated
/// pipe). When `sddl_override` is `None`, falls back to per-user SDDL.
pub fn listen_with_sddl(
    pipe_name: &str,
    sddl_override: Option<&str>,
) -> RpcResult<NamedPipeServer> {
    let sd_string = match sddl_override {
        Some(s) => s.to_string(),
        None => current_user_sddl()
            .ok_or_else(|| RpcError::Other("could not resolve current-user SID".into()))?,
    };
    let pipe = unsafe { create_first_instance(pipe_name, &sd_string) }?;
    Ok(pipe)
}

/// `create_next_instance` variant that pins the DACL.
pub fn create_next_instance_with_sddl(
    pipe_name: &str,
    sddl_override: Option<&str>,
) -> RpcResult<NamedPipeServer> {
    let sd_string = match sddl_override {
        Some(s) => s.to_string(),
        None => current_user_sddl()
            .ok_or_else(|| RpcError::Other("could not resolve current-user SID".into()))?,
    };
    let pipe = unsafe { create_subsequent_instance(pipe_name, &sd_string) }?;
    Ok(pipe)
}

pub async fn connect(pipe_name: &str) -> RpcResult<NamedPipeClient> {
    // Retry on PIPE_BUSY (server saturated) and on FILE_NOT_FOUND
    // (sidecar hasn't created the pipe yet) so a client that wins the
    // race against a freshly-spawned server still connects. Bounded so
    // a truly absent daemon surfaces the error instead of hanging.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        match ClientOptions::new().open(pipe_name) {
            Ok(c) => {
                check_server(&c, pipe_name)?;
                return Ok(c);
            }
            Err(e)
                if matches!(
                    e.raw_os_error(),
                    Some(231) /* ERROR_PIPE_BUSY */ | Some(2) /* ERROR_FILE_NOT_FOUND */
                ) && std::time::Instant::now() < deadline =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                continue;
            }
            Err(e) => return Err(RpcError::Io(e)),
        }
    }
}

unsafe fn create_first_instance(pipe_name: &str, sddl: &str) -> RpcResult<NamedPipeServer> {
    let (mut sa, _sd_drop) = unsafe { build_security_attrs(sddl)? };
    let server = unsafe {
        ServerOptions::new()
            .first_pipe_instance(true)
            .access_inbound(true)
            .access_outbound(true)
            .reject_remote_clients(true)
            .max_instances(254)
            .pipe_mode(tokio::net::windows::named_pipe::PipeMode::Byte)
            .create_with_security_attributes_raw(pipe_name, &mut sa as *mut _ as *mut _)?
    };
    Ok(server)
}

unsafe fn create_subsequent_instance(pipe_name: &str, sddl: &str) -> RpcResult<NamedPipeServer> {
    let (mut sa, _sd_drop) = unsafe { build_security_attrs(sddl)? };
    let server = unsafe {
        ServerOptions::new()
            .first_pipe_instance(false)
            .access_inbound(true)
            .access_outbound(true)
            .reject_remote_clients(true)
            .max_instances(254)
            .pipe_mode(tokio::net::windows::named_pipe::PipeMode::Byte)
            .create_with_security_attributes_raw(pipe_name, &mut sa as *mut _ as *mut _)?
    };
    Ok(server)
}

/// Drop guard around `LocalFree` for the security descriptor.
struct SdDrop(*mut std::ffi::c_void);
impl Drop for SdDrop {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = LocalFree(Some(HLOCAL(self.0)));
            }
        }
    }
}

unsafe fn build_security_attrs(sddl: &str) -> RpcResult<(SECURITY_ATTRIBUTES, SdDrop)> {
    let wide: Vec<u16> = OsStr::new(sddl).encode_wide().chain(Some(0)).collect();
    let mut sd: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR(null_mut());
    let res = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide.as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
    };
    res.map_err(|e| {
        RpcError::Other(format!(
            "ConvertStringSecurityDescriptorToSecurityDescriptorW failed: {e}"
        ))
    })?;
    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.0,
        bInheritHandle: false.into(),
    };
    let drop = SdDrop(sd.0);
    Ok((sa, drop))
}

fn current_user_sddl() -> Option<String> {
    let sid = current_user_sid_string()?;
    // SDDL: D:(A;;GA;;;<sid>)(A;;GA;;;SY)
    //   D: = DACL section
    //   A = Access Allowed ACE
    //   GA = GENERIC_ALL
    //   SY = NT AUTHORITY\SYSTEM
    Some(format!("D:(A;;GA;;;{sid})(A;;GA;;;SY)"))
}

fn current_user_sid_string() -> Option<String> {
    // SAFETY: the token is this process's own, closed before returning.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let sid = token_user_sid(token);
        let _ = CloseHandle(token);
        sid
    }
}

/// The account a process runs as, as `S-1-…`; `None` when it cannot be
/// asked (another account's process, as a rule).
fn process_user_sid(pid: u32) -> Option<String> {
    // SAFETY: both handles are closed before returning.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut token = HANDLE::default();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token);
        let _ = CloseHandle(process);
        opened.ok()?;
        let sid = token_user_sid(token);
        let _ = CloseHandle(token);
        sid
    }
}

/// The user a token belongs to, as `S-1-…`. The caller closes the token.
unsafe fn token_user_sid(token: HANDLE) -> Option<String> {
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;

    unsafe {
        let mut len: u32 = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0_u8; len as usize];
        GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut _),
            len,
            &mut len,
        )
        .ok()?;
        let tu = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_str: PWSTR = PWSTR::null();
        let psid = PSID(tu.User.Sid.0);
        if ConvertSidToStringSidW(psid, &mut sid_str).is_err() || sid_str.is_null() {
            return None;
        }
        let mut len: usize = 0;
        let mut p = sid_str.0;
        while *p != 0 {
            len += 1;
            p = p.add(1);
        }
        let slice = std::slice::from_raw_parts(sid_str.0, len);
        let s = String::from_utf16_lossy(slice);
        let _ = LocalFree(Some(HLOCAL(sid_str.0 as _)));
        Some(s)
    }
}

/// ⛔ Who serves the pipe this client reached (Gemini's review, S-12).
/// Pipe names are machine-wide: another account could take a daemon's name
/// before it starts, or add instances of its own to the service's pipe, and
/// answer with forged search hits, each one a path the app then lets the
/// person open, delete or rename.
fn check_server(client: &NamedPipeClient, pipe_name: &str) -> RpcResult<()> {
    use std::os::windows::io::AsRawHandle;

    let mut pid = 0_u32;
    // SAFETY: the handle is the open client end, alive for the call.
    unsafe { GetNamedPipeServerProcessId(HANDLE(client.as_raw_handle()), &mut pid) }
        .map_err(|e| RpcError::Other(format!("could not ask who serves the pipe: {e}")))?;
    if served_by_the_right_process(pipe_name, pid) {
        Ok(())
    } else {
        Err(RpcError::Other(format!(
            "refusing the pipe: it is not served by the indexer this account runs \
             (process {pid})"
        )))
    }
}

/// The service's pipe must be served by the process the Service Control
/// Manager started as the service; any other pipe by a process of this
/// same account.
fn served_by_the_right_process(pipe_name: &str, server_pid: u32) -> bool {
    if pipe_name.eq_ignore_ascii_case(&crate::path::service_pipe_name()) {
        return server_pid != 0 && service_process_id() == Some(server_pid);
    }
    match (process_user_sid(server_pid), current_user_sid_string()) {
        (Some(server), Some(me)) => server == me,
        _ => false,
    }
}

/// The process the Service Control Manager runs as the indexer's service,
/// while it runs.
fn service_process_id() -> Option<u32> {
    use windows::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatusEx, SC_MANAGER_CONNECT,
        SC_STATUS_PROCESS_INFO, SERVICE_QUERY_STATUS, SERVICE_STATUS_PROCESS,
    };

    let name: Vec<u16> = OsStr::new(crate::path::WINDOWS_SERVICE_NAME)
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: each handle is closed once; the buffer is the
    // SERVICE_STATUS_PROCESS the call fills, alive for the call.
    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT).ok()?;
        let pid = OpenServiceW(scm, PCWSTR(name.as_ptr()), SERVICE_QUERY_STATUS)
            .ok()
            .and_then(|service| {
                let mut status = SERVICE_STATUS_PROCESS::default();
                let bytes = std::slice::from_raw_parts_mut(
                    (&mut status as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                    std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
                );
                let mut needed = 0_u32;
                let asked =
                    QueryServiceStatusEx(service, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed);
                let _ = CloseServiceHandle(service);
                asked.ok().map(|()| status.dwProcessId)
            });
        let _ = CloseServiceHandle(scm);
        pid.filter(|pid| *pid != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-12 (Gemini, 2026-12-01): a per-user pipe is trusted only when this
    /// same account serves it, the service's pipe only when the Service
    /// Control Manager's own process does.
    #[test]
    fn a_pipe_is_trusted_only_from_its_own_server() {
        let me = std::process::id();
        assert!(served_by_the_right_process(
            r"\\.\pipe\freally-test-anything",
            me
        ));
        // The System process (4) is another account.
        assert!(!served_by_the_right_process(
            r"\\.\pipe\freally-test-anything",
            4
        ));
        assert!(!served_by_the_right_process(
            r"\\.\pipe\freally-test-anything",
            0
        ));
        // This test is not the installed service.
        assert!(!served_by_the_right_process(
            &crate::path::service_pipe_name(),
            me
        ));
    }

    /// And over a real pipe: the service's name taken by an ordinary
    /// process is refused at connect. (Skipped while the real service holds
    /// the name.)
    #[tokio::test]
    async fn a_squatted_service_pipe_is_refused() {
        let name = crate::path::service_pipe_name();
        let Ok(_squatter) = listen(&name) else {
            eprintln!("the service's pipe is held (the service runs): skipped");
            return;
        };
        let err = connect(&name).await.expect_err("a squatter was trusted");
        assert!(
            err.to_string().contains("not served by the indexer"),
            "{err}"
        );
    }
}
