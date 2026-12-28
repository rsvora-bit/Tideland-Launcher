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
