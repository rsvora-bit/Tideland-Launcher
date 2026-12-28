use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserDetection {
    pub chrome_path: Option<String>,
    pub edge_path: Option<String>,
    pub platform: String,
    pub stage_note: Option<String>,
}

pub fn configure_hidden_std_command(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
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

    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        (None, None)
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
        let _ = (version_id, display_name);
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "Desktop shortcut is planned for Stage 2.",
        ))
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
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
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
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "macOS app_data_root is stubbed for Stage 2.",
        ))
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
        let _ = path;
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "Finder integration is planned for Stage 2.",
        ))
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
            platform: "windows".to_string(),
            stage_note: None,
        })
    }

    #[cfg(target_os = "macos")]
    {
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "Browser detection for macOS is planned for Stage 2.",
        ))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(BrowserDetection {
            chrome_path: None,
            edge_path: None,
            platform: std::env::consts::OS.to_string(),
            stage_note: Some("Nepodporovaná platforma v Etapě 1.".to_string()),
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
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "macOS npm runner is planned for Stage 2.",
        ))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Spuštění npm buildu je v Etapě 1 dostupné pouze na Windows.",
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

    #[cfg(target_os = "macos")]
    {
        let _ = pid;
        Err(AppError::new(
            "MACOS_STAGE_2",
            "Podpora macOS je plánovaná v Etapě 2.",
            "Process tree termination on macOS is planned for Stage 2.",
        ))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = pid;
        Err(AppError::new(
            "UNSUPPORTED_OS",
            "Ukončení procesu není na této platformě podporováno.",
            std::env::consts::OS,
        ))
    }
}
