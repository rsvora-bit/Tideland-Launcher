use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{PoisonError, RwLock};

/// One version for every platform.
pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// macOS cannot create a socket that is close-on-exec from the start. A process spawned between
/// `socket()` and `fcntl(FD_CLOEXEC)` inherits the listener and keeps the port busy until it exits.
/// Spawning holds this lock for reading, creating a listener holds it for writing.
static SPAWN_LOCK: RwLock<()> = RwLock::new(());

pub fn spawn_guarded(cmd: &mut Command) -> std::io::Result<Child> {
    let _guard = SPAWN_LOCK.read().unwrap_or_else(PoisonError::into_inner);
    cmd.spawn()
}

pub fn spawn_tokio_guarded(
    cmd: &mut tokio::process::Command,
) -> std::io::Result<tokio::process::Child> {
    let _guard = SPAWN_LOCK.read().unwrap_or_else(PoisonError::into_inner);
    cmd.spawn()
}

/// Like `Command::output`, but only the spawn itself holds the lock.
pub fn output_guarded(cmd: &mut Command) -> std::io::Result<Output> {
    spawn_guarded(cmd.stdout(Stdio::piped()).stderr(Stdio::piped()))?.wait_with_output()
}

pub fn bind_listener_guarded(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let _guard = SPAWN_LOCK.write().unwrap_or_else(PoisonError::into_inner);
    TcpListener::bind(addr)
}

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserDetection {
    pub chrome_path: Option<String>,
    pub edge_path: Option<String>,
    #[serde(default)]
    pub brave_path: Option<String>,
    #[serde(default)]
    pub arc_path: Option<String>,
    #[serde(default)]
    pub safari_path: Option<String>,
    pub platform: String,
    pub stage_note: Option<String>,
}

pub fn configure_hidden_std_command(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Own process group, so `kill_process_tree` can signal the whole tree at once.
        cmd.process_group(0);
    }
    #[cfg(target_os = "macos")]
    cmd.env("PATH", macos::tool_search_path());
}

pub fn configure_git_std_command(cmd: &mut Command) {
    configure_hidden_std_command(cmd);
    cmd.env("GIT_TERMINAL_PROMPT", "0");
}

pub fn disk_space_info(path: &Path) -> (Option<u64>, Option<u64>) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(
                lpDirectoryName: *const u16,
                lpFreeBytesAvailableToCaller: *mut u64,
                lpTotalNumberOfBytes: *mut u64,
                lpTotalNumberOfFreeBytes: *mut u64,
            ) -> i32;
        }

        let target = if path.exists() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        let mut wide: Vec<u16> = target.as_os_str().encode_wide().collect();
        wide.push(0);

        let mut free_avail: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free_avail,
                &mut total_bytes,
                &mut total_free,
            )
        };
        if ok != 0 {
            (Some(free_avail), Some(total_bytes))
        } else {
            (None, None)
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;

        let target = path.ancestors().find(|p| p.exists()).unwrap_or(path);
        let Ok(c_path) = std::ffi::CString::new(target.as_os_str().as_bytes()) else {
            return (None, None);
        };
        let mut stats = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
        // SAFETY: `c_path` is NUL-terminated and `stats` is a valid, zero-initialized out pointer.
        let stats = unsafe {
            if libc::statvfs(c_path.as_ptr(), stats.as_mut_ptr()) != 0 {
                return (None, None);
            }
            stats.assume_init()
        };
        // Field widths differ between macOS (u32) and Linux (u64).
        #[allow(clippy::unnecessary_cast)]
        let (unit, avail, total) = (
            stats.f_frsize as u64,
            stats.f_bavail as u64,
            stats.f_blocks as u64,
        );
        (
            Some(avail.saturating_mul(unit)),
            Some(total.saturating_mul(unit)),
        )
    }
}

pub fn create_desktop_shortcut(version_id: &str, display_name: &str) -> Result<String, AppError> {
    if !crate::config::is_safe_identifier(version_id) {
        return Err(AppError::invalid_input(
            "Neplatný identifikátor verze pro zástupce.",
            version_id.to_string(),
        ));
    }
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|err| {
            AppError::io("Nepodařilo se zjistit cestu ke spustitelnému souboru launcheru.", err)
        })?;
        let safe_file: String = display_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let lnk_name = format!("Tideland - {}.lnk", safe_file.trim());

        let ps_script = "$desktop = [Environment]::GetFolderPath('Desktop'); if (-not $desktop) { throw 'Desktop path unavailable' }; $lnk = Join-Path $desktop $env:TL_SHORTCUT_NAME; $w = New-Object -ComObject WScript.Shell; $s = $w.CreateShortcut($lnk); $s.TargetPath = $env:TL_SHORTCUT_EXE; $s.Arguments = $env:TL_SHORTCUT_ARGS; $s.Description = $env:TL_SHORTCUT_DESC; $s.Save(); Write-Output $lnk";
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
            .env("TL_SHORTCUT_NAME", &lnk_name)
            .env("TL_SHORTCUT_EXE", &exe)
            .env("TL_SHORTCUT_ARGS", format!("--launch=version:{version_id}"))
            .env("TL_SHORTCUT_DESC", format!("Spustit Tideland ({display_name})"));
        configure_hidden_std_command(&mut cmd);

        let out = cmd.output().map_err(|err| {
            AppError::io("Nepodařilo se spustit PowerShell pro vytvoření zástupce.", err)
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(AppError::io(
                "Vytvoření zástupce na ploše selhalo.",
                std::io::Error::other(stderr),
            ));
        }
        let created = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(created)
    }

    #[cfg(target_os = "macos")]
    {
        macos::create_desktop_command(version_id, display_name)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (version_id, display_name);
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Vytváření zástupců není na této platformě podporováno.",
            std::env::consts::OS,
        ))
    }
}

pub fn configure_hidden_tokio_command(cmd: &mut tokio::process::Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(target_os = "macos")]
    cmd.env("PATH", macos::tool_search_path());
}

pub fn app_data_root() -> Result<PathBuf, AppError> {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            let p = PathBuf::from(local_app_data);
            if !p.as_os_str().is_empty() {
                return Ok(p.join("TidelandLauncher"));
            }
        }
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let p = PathBuf::from(profile);
            if !p.as_os_str().is_empty() {
                return Ok(p.join("AppData").join("Local").join("TidelandLauncher"));
            }
        }
        Err(AppError::new(
            "APP_DATA_UNAVAILABLE",
            "Nepodařilo se určit složku %LOCALAPPDATA% pro uložení dat launcheru.",
            "Neither LOCALAPPDATA nor USERPROFILE environment variable is set.",
        ))
    }

    #[cfg(target_os = "macos")]
    {
        macos::home_dir()
            .map(|home| macos::app_data_root_in(&home))
            .ok_or_else(|| {
                AppError::new(
                    "APP_DATA_UNAVAILABLE",
                    "Nepodařilo se určit domovskou složku pro uložení dat launcheru.",
                    "HOME environment variable is not set to an absolute path.",
                )
            })
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Tento operační systém zatím není podporován.",
            std::env::consts::OS,
        ))
    }
}

pub fn open_in_file_manager(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::not_found(
            "Cílová složka neexistuje.",
            path.display().to_string(),
        ));
    }

    #[cfg(target_os = "windows")]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        Command::new("explorer.exe")
            .arg(target)
            .spawn()
            .map_err(|err| {
                AppError::io("Nepodařilo se otevřít složku v Průzkumníku Windows.", err)
            })?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        macos::run_open(
            &[target.as_os_str()],
            "Nepodařilo se otevřít složku ve Finderu.",
        )
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = path;
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Otevření správce souborů není na této platformě implementováno.",
            std::env::consts::OS,
        ))
    }
}

pub fn detect_browsers() -> Result<BrowserDetection, AppError> {
    #[cfg(target_os = "windows")]
    {
        let mut chrome_candidates: Vec<PathBuf> = Vec::new();
        let mut edge_candidates: Vec<PathBuf> = Vec::new();

        for env_key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(env_key) {
                let root = PathBuf::from(base);
                chrome_candidates.push(root.join("Google").join("Chrome").join("Application").join("chrome.exe"));
                edge_candidates.push(root.join("Microsoft").join("Edge").join("Application").join("msedge.exe"));
            }
        }

        let chrome_path = chrome_candidates
            .into_iter()
            .find(|p| p.is_file())
            .map(|p| p.to_string_lossy().to_string());
        let edge_path = edge_candidates
            .into_iter()
            .find(|p| p.is_file())
            .map(|p| p.to_string_lossy().to_string());

        Ok(BrowserDetection {
            chrome_path,
            edge_path,
            brave_path: None,
            arc_path: None,
            safari_path: None,
            platform: "windows".to_string(),
            stage_note: None,
        })
    }

    #[cfg(target_os = "macos")]
    {
        Ok(macos::detect_browsers_in(&macos::application_dirs()))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(BrowserDetection {
            chrome_path: None,
            edge_path: None,
            brave_path: None,
            arc_path: None,
            safari_path: None,
            platform: std::env::consts::OS.to_string(),
            stage_note: Some("Nepodporovaná platforma.".to_string()),
        })
    }
}

pub fn npm_executable() -> Result<&'static str, AppError> {
    #[cfg(target_os = "windows")]
    {
        Ok("npm.cmd")
    }

    #[cfg(target_os = "macos")]
    {
        // Fail before the build starts: apps opened from Finder do not inherit the shell PATH.
        if macos::find_in_path(&macos::tool_search_path(), "npm").is_none() {
            return Err(AppError::not_found(
                "Node.js nebyl nalezen. Nainstalujte Node.js 20 nebo novější z nodejs.org a zkuste to znovu.",
                "npm not found in PATH, Homebrew, nvm, fnm, Volta, asdf or mise directories",
            ));
        }
        Ok("npm")
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Spuštění npm buildu není na této platformě podporováno.",
            std::env::consts::OS,
        ))
    }
}

pub fn kill_process_tree(pid: u32) -> Result<(), AppError> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("taskkill.exe");
        cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
        configure_hidden_std_command(&mut cmd);
        let output = cmd.output().map_err(|err| {
            AppError::io("Nepodařilo se ukončit strom procesů buildu.", err)
        })?;
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        // Process may already have exited right before taskkill ran.
        // Exit code 128 on Windows taskkill indicates the target PID no longer exists (locale-independent).
        if output.status.code() == Some(128)
            || stderr.contains("not found")
            || stderr.contains("nebyl nalezen")
        {
            return Ok(());
        }
        Err(AppError::new(
            "PROCESS_KILL_FAILED",
            "Nepodařilo se ukončit běžící proces buildu.",
            if stderr.is_empty() {
                format!("taskkill exited with status {}", output.status)
            } else {
                stderr
            },
        ))
    }

    #[cfg(unix)]
    {
        kill_unix_process_group(pid)
    }
}

/// SIGTERM for the whole group, then SIGKILL for whatever is still alive after two seconds.
#[cfg(unix)]
fn kill_unix_process_group(pid: u32) -> Result<(), AppError> {
    const GRACE_STEPS: u32 = 40;
    const GRACE_STEP: std::time::Duration = std::time::Duration::from_millis(50);

    // `killpg(0 | 1)` would hit the launcher's own group or launchd.
    let Some(group) = i32::try_from(pid).ok().filter(|p| *p > 1) else {
        return Err(AppError::invalid_input(
            "Neplatné číslo procesu buildu.",
            format!("pid={pid}"),
        ));
    };

    // SAFETY: plain signal syscalls with a validated positive id.
    if unsafe { libc::killpg(group, libc::SIGTERM) } != 0 {
        let err = std::io::Error::last_os_error();
        return match err.raw_os_error() {
            // macOS reports EPERM for a group that only contains zombies.
            Some(libc::EPERM) => Ok(()),
            Some(libc::ESRCH) => {
                // Not a group leader (or already gone): signal the single process.
                request_process_quit(pid);
                Ok(())
            }
            _ => Err(AppError::new(
                "PROCESS_KILL_FAILED",
                "Nepodařilo se ukončit běžící proces buildu.",
                err.to_string(),
            )),
        };
    }

    for _ in 0..GRACE_STEPS {
        std::thread::sleep(GRACE_STEP);
        if unsafe { libc::killpg(group, 0) } != 0 {
            return Ok(());
        }
    }
    unsafe {
        libc::killpg(group, libc::SIGKILL);
    }
    Ok(())
}

/// Politely asks one process to quit. Windows keeps the v0.5.2 behavior and leaves the browser open.
pub fn request_process_quit(pid: u32) {
    #[cfg(unix)]
    if let Some(raw) = i32::try_from(pid).ok().filter(|p| *p > 1) {
        // SAFETY: plain signal syscall with a validated positive pid.
        unsafe {
            libc::kill(raw, libc::SIGTERM);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

/// Name of the npm command shown in logs.
pub const NPM_DISPLAY_NAME: &str = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };

pub const GIT_MISSING_MESSAGE: &str = if cfg!(target_os = "macos") {
    "Git není v systému nainstalován. Pro práci s větvemi spusťte v Terminálu `xcode-select --install`, nebo používejte lokální .zip buildy a GitHub Releases."
} else {
    "Git není v systému nainstalován. Pro práci s větvemi nainstalujte Git pro Windows, nebo používejte lokální .zip buildy a GitHub Releases."
};

/// On macOS `/usr/bin/git` is only a stub that opens an installer dialog until the
/// Command Line Tools exist, so it must not be started from a background check.
pub fn git_ready() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::git_ready()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[cfg(any(target_os = "macos", all(test, unix)))]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub mod macos;

#[cfg(all(test, unix))]
mod unix_tests {
    use super::*;

    #[test]
    fn kill_process_tree_stops_children_and_grandchildren() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pid_file = dir.path().join("grandchild.pid");
        let mut cmd = Command::new("/bin/sh");
        // The parent ignores SIGTERM, which also exercises the SIGKILL fallback.
        cmd.args(["-c", "trap '' TERM; sleep 60 & echo $! > \"$OUT\"; while :; do wait; sleep 0.1; done"])
            .env("OUT", &pid_file)
            .stdout(Stdio::null());
        configure_hidden_std_command(&mut cmd);
        let mut child = spawn_guarded(&mut cmd).expect("spawn");

        let grandchild = (0..100)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(20));
                std::fs::read_to_string(&pid_file).ok()?.trim().parse::<i32>().ok()
            })
            .expect("grandchild pid");

        kill_process_tree(child.id()).expect("kill");
        assert!(!child.wait().expect("wait").success());
        let gone = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let alive = unsafe { libc::kill(grandchild, 0) } == 0;
            let zombie = std::fs::read_to_string(format!("/proc/{grandchild}/stat"))
                .is_ok_and(|s| s.contains(") Z "));
            !alive || zombie
        });
        assert!(gone, "grandchild {grandchild} survived");
    }

    #[test]
    fn kill_process_tree_rejects_reserved_pids() {
        for pid in [0, 1, u32::MAX] {
            assert!(kill_process_tree(pid).is_err());
        }
    }

    #[test]
    fn disk_space_is_reported_even_for_a_missing_folder() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (free, total) = disk_space_info(&dir.path().join("a").join("b"));
        assert!(total.expect("total") >= free.expect("free"));
    }
}
