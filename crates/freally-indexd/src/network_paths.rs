//! Build 13 (TASK-072): whether a folder is on another machine: a Windows share (`\\server\
//! share`) or a mapped network drive, or a share mounted on macOS or Linux (SMB, NFS, AFP,
//! WebDAV, SSHFS and their kin). Such a folder has no change journal this PC can read: it is
//! rescanned on its schedule, never watched.

/// Whether `path` names a folder on another machine.
pub fn is_network_path(path: &str) -> bool {
    if is_unc(path) {
        return true;
    }
    #[cfg(windows)]
    {
        drive_is_remote(path)
    }
    #[cfg(target_os = "linux")]
    {
        let mounts = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
        mount_type_of(path, &linux_mounts(&mounts)).is_some_and(network_fs)
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/sbin/mount")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        mount_type_of(path, &mac_mounts(&out)).is_some_and(network_fs)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

/// A Windows network path: `\\server\share…`, `//server/share…` or `\\?\UNC\server\share…`;
/// never a device path (`\\.\`, `\\?\C:`).
pub(crate) fn is_unc(path: &str) -> bool {
    let p = path.replace('/', "\\");
    if let Some(rest) = p.strip_prefix(r"\\?\") {
        return rest.len() > 4 && rest[..4].eq_ignore_ascii_case(r"UNC\");
    }
    p.strip_prefix(r"\\").is_some_and(|rest| {
        !rest.starts_with('.')
            && !rest.starts_with('?')
            && rest.contains('\\')
            && !rest.starts_with('\\')
    })
}

/// The file systems that live on another machine.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
pub(crate) fn network_fs(fs: &str) -> bool {
    matches!(
        fs,
        "nfs"
            | "nfs4"
            | "cifs"
            | "smb3"
            | "smbfs"
            | "afpfs"
            | "webdav"
            | "davfs"
            | "fuse.davfs"
            | "9p"
            | "afs"
            | "ceph"
            | "glusterfs"
            | "fuse.glusterfs"
            | "fuse.sshfs"
            | "sshfs"
            | "fuse.rclone"
    )
}

/// The file system of the mount `path` lies under: the longest mount point it starts with.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
pub(crate) fn mount_type_of<'a>(path: &str, mounts: &'a [(String, String)]) -> Option<&'a str> {
    mounts
        .iter()
        .filter(|(at, _)| {
            path == at || path.starts_with(&format!("{}/", at.trim_end_matches('/'))) || at == "/"
        })
        .max_by_key(|(at, _)| at.len())
        .map(|(_, fs)| fs.as_str())
}

/// `/proc/self/mounts`: `device mountpoint fstype options …`, spaces in a mount point as `\040`.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn linux_mounts(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let mut cols = l.split_whitespace();
            let (_, at, fs) = (cols.next()?, cols.next()?, cols.next()?);
            Some((at.replace("\\040", " "), fs.to_string()))
        })
        .collect()
}

/// macOS's `mount`: `//user@server/share on /Volumes/share (smbfs, nodev, …)`.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn mac_mounts(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let (_, rest) = l.split_once(" on ")?;
            let (at, kind) = rest.rsplit_once(" (")?;
            let fs = kind.split([',', ')']).next()?.trim();
            Some((at.to_string(), fs.to_string()))
        })
        .collect()
}

/// A drive letter Windows says is a network drive (`GetDriveTypeW` = `DRIVE_REMOTE`).
#[cfg(windows)]
fn drive_is_remote(path: &str) -> bool {
    use windows::Win32::Storage::FileSystem::GetDriveTypeW;
    let b = path.as_bytes();
    if b.len() < 2 || b[1] != b':' || !b[0].is_ascii_alphabetic() {
        return false;
    }
    let root: Vec<u16> = format!("{}:\\", b[0] as char)
        .encode_utf16()
        .chain(Some(0))
        .collect();
    const DRIVE_REMOTE: u32 = 4;
    // SAFETY: `root` is a NUL-terminated wide string that outlives the call.
    unsafe { GetDriveTypeW(windows::core::PCWSTR(root.as_ptr())) == DRIVE_REMOTE }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_windows_share_is_on_another_machine() {
        for p in [
            r"\\nas\music",
            r"\\nas\music\Albums",
            "//nas/music",
            r"\\?\UNC\nas\music",
        ] {
            assert!(is_unc(p), "{p}");
        }
        for p in [
            r"C:\Users",
            r"\\.\PhysicalDrive0",
            r"\\?\C:\Users",
            r"\\nas",
            "/home/me",
            r"\\\x",
        ] {
            assert!(!is_unc(p), "{p}");
        }
    }

    #[test]
    fn a_share_mounted_on_linux_or_a_mac_is_found_by_its_mount() {
        let linux = linux_mounts(
            "/dev/sda1 / ext4 rw 0 0\n//nas/music /mnt/music cifs rw 0 0\nnas:/srv /mnt/srv\\040x nfs4 rw 0 0\n",
        );
        assert_eq!(mount_type_of("/mnt/music/Albums", &linux), Some("cifs"));
        assert_eq!(mount_type_of("/mnt/srv x/a", &linux), Some("nfs4"));
        assert_eq!(
            mount_type_of("/mnt/musicbox", &linux),
            Some("ext4"),
            "a mount point is a whole name"
        );
        assert!(network_fs("cifs") && network_fs("nfs4") && !network_fs("ext4"));

        let mac = mac_mounts(
            "/dev/disk3s1 on / (apfs, local, journaled)\n//me@nas/music on /Volumes/music (smbfs, nodev, nosuid, mounted by me)\n",
        );
        assert_eq!(mount_type_of("/Volumes/music/Albums", &mac), Some("smbfs"));
        assert_eq!(mount_type_of("/Users/me", &mac), Some("apfs"));
        assert!(network_fs("smbfs") && !network_fs("apfs"));
    }
}
