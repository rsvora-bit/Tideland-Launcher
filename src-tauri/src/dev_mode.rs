use crate::error::AppError;
use crate::platform;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevRepoStatus {
    pub configured: bool,
    pub valid: bool,
    pub repo_path: Option<String>,
    pub package_name: Option<String>,
    pub package_version: Option<String>,
    pub git_branch: Option<String>,
    pub git_commit: Option<String>,
    pub has_uncommitted_changes: bool,
    pub changed_files_count: usize,
    pub dist_ready: bool,
    pub dist_modified_at: Option<String>,
    pub validation_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildLogEvent {
    pub stream: String, // "stdout" | "stderr" | "system"
    pub line: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildStatusEvent {
    pub running: bool,
    pub success: Option<bool>,
    pub cancelled: bool,
    pub exit_code: Option<i32>,
    pub message: String,
}

pub struct ActiveBuildHandle {
    pub pid: Option<u32>,
    pub cancelled: Arc<AtomicBool>,
}

pub fn validate_dev_repo_dir(path: &Path) -> Result<(), AppError> {
    if !path.is_dir() {
        return Err(AppError::not_found(
            "Vybraná složka dev repozitáře neexistuje.",
            path.display().to_string(),
        ));
    }
    if !path.join("package.json").is_file() {
        return Err(AppError::invalid_input(
            "Ve vybrané složce chybí soubor package.json (nejde o repozitář Tideland).",
            path.display().to_string(),
        ));
    }
    if !path.join("vite.config.ts").is_file() {
        return Err(AppError::invalid_input(
            "Ve vybrané složce chybí soubor vite.config.ts.",
            path.display().to_string(),
        ));
    }
    Ok(())
}

pub fn inspect_dev_repo(repo_path: Option<&str>) -> DevRepoStatus {
    let Some(raw_path) = repo_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return DevRepoStatus {
            configured: false,
            valid: false,
            repo_path: None,
            package_name: None,
            package_version: None,
            git_branch: None,
            git_commit: None,
            has_uncommitted_changes: false,
            changed_files_count: 0,
            dist_ready: false,
            dist_modified_at: None,
            validation_error: None,
        };
    };

    let path = PathBuf::from(raw_path);
    if let Err(err) = validate_dev_repo_dir(&path) {
        return DevRepoStatus {
            configured: true,
            valid: false,
            repo_path: Some(raw_path.to_string()),
            package_name: None,
            package_version: None,
            git_branch: None,
            git_commit: None,
            has_uncommitted_changes: false,
            changed_files_count: 0,
            dist_ready: false,
            dist_modified_at: None,
            validation_error: Some(err.message),
        };
    }

    let (package_name, package_version) = read_package_metadata(&path.join("package.json"));
    let git_branch = run_git_read(&path, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let git_commit = run_git_read(&path, &["rev-parse", "--short", "HEAD"]);
    let status_lines = run_git_read(&path, &["status", "--short"])
        .map(|s| {
            s.lines()
                .filter(|line| !line.trim().is_empty())
                .count()
        })
        .unwrap_or(0);

    let dist_index = path.join("dist").join("index.html");
    let dist_ready = dist_index.is_file();
    let dist_modified_at = if dist_ready {
        fs::metadata(&dist_index)
            .ok()
            .and_then(|m| m.modified().ok())
            .map(|st| {
                let dt: DateTime<Local> = DateTime::from(st);
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            })
    } else {
        None
    };

    DevRepoStatus {
        configured: true,
        valid: true,
        repo_path: Some(path.to_string_lossy().to_string()),
        package_name,
        package_version,
        git_branch,
        git_commit,
        has_uncommitted_changes: status_lines > 0,
        changed_files_count: status_lines,
        dist_ready,
        dist_modified_at,
        validation_error: None,
    }
}

fn read_package_metadata(pkg_path: &Path) -> (Option<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(pkg_path) else {
        return (None, None);
    };
    let Ok(json) = serde_json::from_str::<Value>(&raw) else {
        return (None, None);
    };
    let name = json
        .get("name")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let version = json
        .get("version")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    (name, version)
}

fn run_git_read(repo_path: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo_path).args(args);
    platform::configure_hidden_std_command(&mut cmd);
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub async fn start_dev_build(
    app: AppHandle,
    repo_path: PathBuf,
    active_build: Arc<Mutex<Option<ActiveBuildHandle>>>,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    validate_dev_repo_dir(&repo_path)?;
    let npm_cmd = platform::npm_executable()?;

    let mut guard = active_build.lock().await;
    if guard.is_some() {
        return Err(AppError::conflict(
            "Build dev repozitáře již běží.",
            "active_build is occupied",
        ));
    }

    let mut cmd = TokioCommand::new(npm_cmd);
    cmd.args(["run", "build"])
        .current_dir(&repo_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_hidden_tokio_command(&mut cmd);

    let mut child = cmd.spawn().map_err(|err| {
        AppError::io(
            "Nepodařilo se spustit `npm.cmd run build`. Zkontrolujte instalaci Node.js.",
            err,
        )
    })?;

    let pid = child.id();
    let cancelled_flag = Arc::new(AtomicBool::new(false));
    *guard = Some(ActiveBuildHandle {
        pid,
        cancelled: cancelled_flag.clone(),
    });
    drop(guard);

    let _ = app.emit(
        "build-status",
        BuildStatusEvent {
            running: true,
            success: None,
            cancelled: false,
            exit_code: None,
            message: "Probíhá sestavení dev buildu (`npm run build`)…".to_string(),
        },
    );
    log_sink("info", &format!("Spuštěn dev build v {}", repo_path.display()));

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let app_out = app.clone();
    let sink_out = log_sink.clone();
    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                sink_out("build", &line);
                let _ = app_out.emit(
                    "build-log",
                    BuildLogEvent {
                        stream: "stdout".to_string(),
                        line,
                        timestamp: Local::now().format("%H:%M:%S").to_string(),
                    },
                );
            }
        }
    });

    let app_err = app.clone();
    let sink_err = log_sink.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                sink_err("warn", &line);
                let _ = app_err.emit(
                    "build-log",
                    BuildLogEvent {
                        stream: "stderr".to_string(),
                        line,
                        timestamp: Local::now().format("%H:%M:%S").to_string(),
                    },
                );
            }
        }
    });

    tokio::spawn(async move {
        let status_res = child.wait().await;
        let _ = stdout_task.await;
        let _ = stderr_task.await;

        {
            let mut guard = active_build.lock().await;
            *guard = None;
        }

        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        match status_res {
            Ok(status) => {
                let code = status.code();
                let success = status.success() && !was_cancelled;
                let message = if was_cancelled {
                    "Sestavení bylo zrušeno uživatelem.".to_string()
                } else if success {
                    "Dev build byl úspěšně sestaven (dist/ je připraveno).".to_string()
                } else {
                    format!(
                        "Sestavení selhalo (návratový kód {}). Zkontrolujte panel logů.",
                        code.unwrap_or(-1)
                    )
                };

                log_sink(if success { "info" } else { "error" }, &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(success),
                        cancelled: was_cancelled,
                        exit_code: code,
                        message,
                    },
                );
            }
            Err(err) => {
                let message = format!("Čekání na dokončení buildu selhalo: {err}");
                log_sink("error", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(false),
                        cancelled: was_cancelled,
                        exit_code: None,
                        message,
                    },
                );
            }
        }
    });

    Ok(())
}

pub async fn cancel_dev_build(
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
) -> Result<(), AppError> {
    let guard = active_build.lock().await;
    let Some(handle) = guard.as_ref() else {
        return Err(AppError::not_found(
            "Momentálně neběží žádný build ke zrušení.",
            "active_build is None",
        ));
    };
    handle.cancelled.store(true, Ordering::SeqCst);
    if let Some(pid) = handle.pid {
        platform::kill_process_tree(pid)?;
    }
    Ok(())
}
