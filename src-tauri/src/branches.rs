use crate::config::{is_safe_branch_name, LauncherConfig};
use crate::dev_mode::{ActiveBuildHandle, BuildStatusEvent};
use crate::error::AppError;
use crate::platform;
use crate::versions::{
    fetch_github_releases, install_dist_dir_as_version, GithubReleaseInfo, InstalledVersion,
    VersionInstallOptions, VersionSource, LAUNCHER_USER_AGENT,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;
use tokio::sync::Mutex;

const TIDELAND_REMOTE_URL: &str = "https://github.com/rsvora-bit/Tideland.git";
const LAUNCHER_RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/rsvora-bit/Tideland-Launcher/releases/latest";
const RELEASES_CACHE_TTL: Duration = Duration::from_secs(180);
const CI_CACHE_TTL: Duration = Duration::from_secs(300);
const LAUNCHER_UPDATE_TTL: Duration = Duration::from_secs(600);
const MAX_CHANGELOG_SNAPSHOT_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteBranchInfo {
    pub name: String,
    pub commit_sha: String,
    pub short_sha: String,
    pub is_main: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BranchCommitSummary {
    pub short_sha: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CiCheckStatus {
    pub state: String, // "success" | "failure" | "pending" | "neutral"
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchUpdateInfo {
    pub branch: String,
    pub remote_sha: String,
    pub remote_short_sha: String,
    pub installed_version_id: Option<String>,
    pub installed_sha: Option<String>,
    pub installed_short_sha: Option<String>,
    pub update_available: bool,
    pub not_installed_yet: bool,
    pub commits_ahead: Option<usize>,
    pub new_commits: Vec<BranchCommitSummary>,
    pub ci_status: Option<CiCheckStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherUpdateInfo {
    pub latest_tag: String,
    pub html_url: String,
    pub update_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub checked_at: String,
    pub git_available: bool,
    pub git_error: Option<String>,
    pub remote_branches: Vec<RemoteBranchInfo>,
    pub branch_updates: Vec<BranchUpdateInfo>,
    pub releases: Vec<GithubReleaseInfo>,
    pub releases_error: Option<String>,
    pub launcher_update: Option<LauncherUpdateInfo>,
}

#[derive(Default)]
pub struct UpdateCaches {
    pub releases: Mutex<Option<(Instant, Vec<GithubReleaseInfo>)>>,
    pub ci: Mutex<HashMap<String, (Instant, Option<CiCheckStatus>)>>,
    pub launcher_release: Mutex<Option<(Instant, Option<LauncherUpdateInfo>)>>,
}

#[derive(Debug, Deserialize)]
struct ApiCheckRunsResponse {
    #[serde(default)]
    check_runs: Vec<ApiCheckRun>,
}

#[derive(Debug, Deserialize)]
struct ApiCheckRun {
    status: String,
    conclusion: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApiLatestRelease {
    tag_name: String,
    html_url: String,
}

pub fn validate_branch_name(branch: &str) -> Result<&str, AppError> {
    let trimmed = branch.trim();
    if !is_safe_branch_name(trimmed) {
        return Err(AppError::invalid_input(
            format!("Neplatný název větve '{trimmed}'."),
            format!("Rejected branch name: {trimmed}"),
        ));
    }
    Ok(trimmed)
}

pub fn check_git_available() -> Result<(), AppError> {
    let mut cmd = Command::new("git");
    cmd.arg("--version");
    platform::configure_hidden_std_command(&mut cmd);
    let output = cmd.output().map_err(|err| {
        AppError::not_found(
            "Git není v systému nainstalován. Pro práci s větvemi nainstalujte Git pro Windows, nebo používejte lokální .zip buildy a GitHub Releases.",
            err.to_string(),
        )
    })?;
    if !output.status.success() {
        return Err(AppError::not_found(
            "Git není správně dostupný. Pro build větví zkontrolujte instalaci Gitu.",
            format!("git --version exited with {}", output.status),
        ));
    }
    Ok(())
}

pub fn parse_ls_remote_heads(stdout: &str) -> Vec<RemoteBranchInfo> {
    let mut branches = Vec::new();
    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        let Some(sha) = parts.next() else { continue };
        let Some(ref_name) = parts.next() else { continue };
        let Some(branch_name) = ref_name.strip_prefix("refs/heads/") else {
            continue;
        };
        if !is_safe_branch_name(branch_name) {
            continue;
        }
        if branch_name != "main" && !branch_name.starts_with("dev/") {
            continue;
        }
        let short_sha: String = sha.chars().take(7).collect();
        branches.push(RemoteBranchInfo {
            name: branch_name.to_string(),
            commit_sha: sha.to_string(),
            short_sha,
            is_main: branch_name == "main",
        });
    }

    branches.sort_by(|a, b| match (a.is_main, b.is_main) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => b.name.cmp(&a.name),
    });

    branches
}

pub fn parse_git_log_oneline(stdout: &str, max_items: usize) -> Vec<BranchCommitSummary> {
    stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(max_items)
        .filter_map(|line| {
            let trimmed = line.trim();
            let (sha, msg) = trimmed.split_once(' ')?;
            Some(BranchCommitSummary {
                short_sha: sha.chars().take(7).collect(),
                message: msg.trim().to_string(),
            })
        })
        .collect()
}

pub fn list_remote_branches() -> Result<Vec<RemoteBranchInfo>, AppError> {
    check_git_available()?;
    let mut cmd = Command::new("git");
    cmd.args(["ls-remote", "--heads", "--", TIDELAND_REMOTE_URL]);
    platform::configure_hidden_std_command(&mut cmd);

    let output = cmd.output().map_err(|err| {
        AppError::network(
            "Nepodařilo se načíst seznam větví z GitHubu (rsvora-bit/Tideland).",
            err.to_string(),
        )
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::network(
            "Nepodařilo se načíst větve z repozitáře rsvora-bit/Tideland.",
            stderr,
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_ls_remote_heads(&stdout))
}

fn git_cache_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("git-cache")
}

fn git_cache_repo_dir(app_data_dir: &Path) -> PathBuf {
    git_cache_root(app_data_dir).join("repo")
}

fn git_cache_worktree_dir(app_data_dir: &Path) -> PathBuf {
    git_cache_root(app_data_dir).join("build-worktree")
}

fn run_git_checked(
    repo_dir: Option<&Path>,
    args: &[&str],
    context_msg: &str,
) -> Result<String, AppError> {
    let mut cmd = Command::new("git");
    if let Some(dir) = repo_dir {
        cmd.arg("-C").arg(dir);
    }
    cmd.args(args);
    platform::configure_hidden_std_command(&mut cmd);

    let output = cmd
        .output()
        .map_err(|err| AppError::io(context_msg, err))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::new(
            "GIT_ERROR",
            context_msg,
            if stderr.is_empty() {
                format!("git exited with {}", output.status)
            } else {
                stderr
            },
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn ensure_internal_repo_fetched(app_data_dir: &Path) -> Result<PathBuf, AppError> {
    check_git_available()?;
    let cache_root = git_cache_root(app_data_dir);
    fs::create_dir_all(&cache_root)
        .map_err(|err| AppError::io("Nepodařilo se vytvořit složku git-cache.", err))?;

    let repo_dir = git_cache_repo_dir(app_data_dir);
    if !repo_dir.join(".git").exists() {
        if repo_dir.exists() {
            let _ = fs::remove_dir_all(&repo_dir);
        }
        let repo_str = repo_dir.to_string_lossy().to_string();
        run_git_checked(
            None,
            &[
                "clone",
                "--filter=blob:none",
                "--no-checkout",
                "--",
                TIDELAND_REMOTE_URL,
                &repo_str,
            ],
            "Nepodařilo se vytvořit interní git cache pro Tideland.",
        )?;
    }

    run_git_checked(
        Some(&repo_dir),
        &["fetch", "--prune", "origin"],
        "Nepodařilo se stáhnout aktualizace větví z GitHubu.",
    )?;

    Ok(repo_dir)
}

fn compute_sha256_file(path: &Path) -> Result<String, AppError> {
    let mut file = fs::File::open(path)
        .map_err(|err| AppError::io("Nepodařilo se otevřít package-lock.json.", err))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|err| AppError::io("Chyba při čtení package-lock.json.", err))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

fn read_package_version_clean(pkg_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(pkg_path).ok()?;
    let json = serde_json::from_str::<Value>(raw.trim_start_matches('\u{FEFF}')).ok()?;
    json.get("version")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn read_bounded_changelog_snapshot(worktree_dir: &Path) -> Option<String> {
    let path = worktree_dir.join("CHANGELOG.md");
    if !path.is_file() {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let slice = if bytes.len() > MAX_CHANGELOG_SNAPSHOT_BYTES {
        &bytes[..MAX_CHANGELOG_SNAPSHOT_BYTES]
    } else {
        &bytes[..]
    };
    Some(String::from_utf8_lossy(slice).trim_start_matches('\u{FEFF}').to_owned())
}

pub async fn check_updates(
    app_data_dir: &Path,
    config: &LauncherConfig,
    installed: &[InstalledVersion],
    caches: &UpdateCaches,
    force: bool,
) -> UpdateCheckResult {
    let checked_at = chrono::Local::now().format("%H:%M:%S").to_string();

    let app_dir_owned = app_data_dir.to_path_buf();
    let tracked = config.tracked_branches.clone();
    let auto_dev = config.auto_track_latest_dev;
    let installed_owned = installed.to_vec();

    let git_future = tokio::task::spawn_blocking(move || -> Result<(Vec<RemoteBranchInfo>, Vec<BranchUpdateInfo>), AppError> {
        let remote_branches = list_remote_branches()?;
        let mut effective_branches: Vec<String> = tracked
            .into_iter()
            .filter(|b| is_safe_branch_name(b))
            .collect();

        if auto_dev && !effective_branches.iter().any(|b| b.starts_with("dev/")) {
            if let Some(first_dev) = remote_branches.iter().find(|b| b.name.starts_with("dev/")) {
                effective_branches.push(first_dev.name.clone());
            }
        }
        if effective_branches.is_empty() {
            effective_branches.push("main".to_string());
        }

        let repo_dir = ensure_internal_repo_fetched(&app_dir_owned).ok();
        let mut updates = Vec::new();

        for branch_name in effective_branches {
            let Some(remote) = remote_branches.iter().find(|r| r.name == branch_name) else {
                continue;
            };

            let latest_installed = installed_owned
                .iter()
                .filter(|v| {
                    v.source == VersionSource::Branch
                        && v.branch.as_deref() == Some(branch_name.as_str())
                })
                .max_by(|a, b| a.installed_at.cmp(&b.installed_at));

            let installed_sha = latest_installed.and_then(|v| v.commit_sha.clone());
            let installed_short_sha = installed_sha
                .as_deref()
                .map(|s| s.chars().take(7).collect::<String>());
            let not_installed_yet = latest_installed.is_none();
            let update_available = match &installed_sha {
                Some(sha) => !same_commit_sha(sha, &remote.commit_sha),
                None => true,
            };

            let mut commits_ahead = None;
            let mut new_commits = Vec::new();

            if update_available {
                if let Some(ref repo) = repo_dir {
                    let target_ref = format!("refs/remotes/origin/{}", remote.name);
                    if let Some(old_sha) = &installed_sha {
                        if is_safe_commit_sha(old_sha) {
                            let range = format!("{old_sha}..{target_ref}");
                            if let Ok(log_out) = run_git_checked(
                                Some(repo),
                                &["log", "--oneline", "-n", "15", "--", &range],
                                "Čtení nových commitů",
                            ) {
                                new_commits = parse_git_log_oneline(&log_out, 15);
                                if let Ok(count_out) = run_git_checked(
                                    Some(repo),
                                    &["rev-list", "--count", &range],
                                    "Počet nových commitů",
                                ) {
                                    commits_ahead = count_out.trim().parse::<usize>().ok();
                                } else if !new_commits.is_empty() {
                                    commits_ahead = Some(new_commits.len());
                                }
                            }
                        }
                    } else if let Ok(log_out) = run_git_checked(
                        Some(repo),
                        &["log", "--oneline", "-n", "5", "--", &target_ref],
                        "Čtení posledních commitů",
                    ) {
                        new_commits = parse_git_log_oneline(&log_out, 5);
                    }
                }
            }

            updates.push(BranchUpdateInfo {
                branch: remote.name.clone(),
                remote_sha: remote.commit_sha.clone(),
                remote_short_sha: remote.short_sha.clone(),
                installed_version_id: latest_installed.map(|v| v.id.clone()),
                installed_sha,
                installed_short_sha,
                update_available,
                not_installed_yet,
                commits_ahead,
                new_commits,
                ci_status: None,
            });
        }

        Ok((remote_branches, updates))
    });

    let (git_available, git_error, remote_branches, mut branch_updates) = match git_future.await {
        Ok(Ok((branches, updates))) => (true, None, branches, updates),
        Ok(Err(err)) => {
            let is_missing_git = err.code == "NOT_FOUND";
            (!is_missing_git, Some(err.message), Vec::new(), Vec::new())
        }
        Err(err) => (
            false,
            Some(format!("Kontrola větví selhala: {err}")),
            Vec::new(),
            Vec::new(),
        ),
    };

    // Fetch optional CI status for each branch head gracefully (never fails the update check).
    for item in &mut branch_updates {
        item.ci_status = fetch_ci_check_status(&item.remote_sha, caches).await;
    }

    // Fetch GitHub Releases with short in-memory cache.
    let (releases, releases_error) = fetch_releases_cached(installed, caches, force).await;

    // Silent check for Tideland-Launcher's own releases.
    let launcher_update = fetch_launcher_update_cached(caches, force).await;

    UpdateCheckResult {
        checked_at,
        git_available,
        git_error,
        remote_branches,
        branch_updates,
        releases,
        releases_error,
        launcher_update,
    }
}

async fn fetch_releases_cached(
    installed: &[InstalledVersion],
    caches: &UpdateCaches,
    force: bool,
) -> (Vec<GithubReleaseInfo>, Option<String>) {
    if !force {
        let guard = caches.releases.lock().await;
        if let Some((ts, cached)) = guard.as_ref() {
            if ts.elapsed() < RELEASES_CACHE_TTL {
                let updated = cached
                    .iter()
                    .cloned()
                    .map(|mut r| {
                        r.installed_version_id = installed
                            .iter()
                            .find(|v| v.release_tag.as_deref() == Some(r.tag_name.as_str()))
                            .map(|v| v.id.clone());
                        r
                    })
                    .collect();
                return (updated, None);
            }
        }
    }

    match fetch_github_releases(installed).await {
        Ok(list) => {
            let mut guard = caches.releases.lock().await;
            *guard = Some((Instant::now(), list.clone()));
            (list, None)
        }
        Err(err) => {
            let guard = caches.releases.lock().await;
            if let Some((_, cached)) = guard.as_ref() {
                (cached.clone(), Some(err.message))
            } else {
                (Vec::new(), Some(err.message))
            }
        }
    }
}

async fn fetch_ci_check_status(sha: &str, caches: &UpdateCaches) -> Option<CiCheckStatus> {
    if !is_safe_commit_sha(sha) {
        return None;
    }

    {
        let guard = caches.ci.lock().await;
        if let Some((ts, cached)) = guard.get(sha) {
            if ts.elapsed() < CI_CACHE_TTL {
                return cached.clone();
            }
        }
    }

    let url = format!("https://api.github.com/repos/rsvora-bit/Tideland/commits/{sha}/check-runs");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .user_agent(LAUNCHER_USER_AGENT)
        .build()
        .ok()?;

    let status_val = match client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            let parsed = resp.json::<ApiCheckRunsResponse>().await.ok();
            parsed.and_then(|data| summarize_check_runs(&data.check_runs))
        }
        _ => None,
    };

    let mut guard = caches.ci.lock().await;
    guard.insert(sha.to_string(), (Instant::now(), status_val.clone()));
    status_val
}

fn summarize_check_runs(runs: &[ApiCheckRun]) -> Option<CiCheckStatus> {
    if runs.is_empty() {
        return None;
    }
    let has_pending = runs.iter().any(|r| r.status != "completed");
    let has_failure = runs.iter().any(|r| {
        matches!(
            r.conclusion.as_deref(),
            Some("failure" | "timed_out" | "action_required" | "cancelled")
        )
    });

    if has_failure {
        Some(CiCheckStatus {
            state: "failure".to_string(),
            summary: "CI hlásí selhání".to_string(),
        })
    } else if has_pending {
        Some(CiCheckStatus {
            state: "pending".to_string(),
            summary: "CI právě běží".to_string(),
        })
    } else {
        Some(CiCheckStatus {
            state: "success".to_string(),
            summary: format!("CI prošlo ({})", runs.len()),
        })
    }
}

async fn fetch_launcher_update_cached(
    caches: &UpdateCaches,
    force: bool,
) -> Option<LauncherUpdateInfo> {
    if !force {
        let guard = caches.launcher_release.lock().await;
        if let Some((ts, cached)) = guard.as_ref() {
            if ts.elapsed() < LAUNCHER_UPDATE_TTL {
                return cached.clone();
            }
        }
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent(LAUNCHER_USER_AGENT)
        .build()
        .ok()?;

    let info = match client
        .get(LAUNCHER_RELEASES_LATEST_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            resp.json::<ApiLatestRelease>().await.ok().map(|rel| {
                let current = env!("CARGO_PKG_VERSION");
                let update_available = is_newer_semver(&rel.tag_name, current);
                LauncherUpdateInfo {
                    latest_tag: rel.tag_name,
                    html_url: rel.html_url,
                    update_available,
                }
            })
        }
        _ => None,
    };

    let mut guard = caches.launcher_release.lock().await;
    *guard = Some((Instant::now(), info.clone()));
    info
}

pub fn is_newer_semver(candidate_tag: &str, current: &str) -> bool {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let clean = s.trim().trim_start_matches(['v', 'V']);
        let core = clean.split('-').next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some((major, minor, patch))
    };
    match (parse(candidate_tag), parse(current)) {
        (Some(c), Some(cur)) => c > cur,
        _ => false,
    }
}

pub fn is_safe_commit_sha(sha: &str) -> bool {
    (7..=40).contains(&sha.len()) && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn same_commit_sha(a: &str, b: &str) -> bool {
    if !is_safe_commit_sha(a) || !is_safe_commit_sha(b) {
        return false;
    }
    let al = a.to_ascii_lowercase();
    let bl = b.to_ascii_lowercase();
    al == bl || al.starts_with(&bl) || bl.starts_with(&al)
}

async fn run_cancellable_npm_step(
    repo_dir: &Path,
    npm_args: &[&str],
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
    cancelled_flag: &Arc<AtomicBool>,
    log_sink: &Arc<dyn Fn(&str, &str) + Send + Sync>,
    step_label: &str,
) -> Result<(), AppError> {
    let npm_cmd = platform::npm_executable()?;

    let mut cmd = TokioCommand::new(npm_cmd);
    cmd.args(npm_args)
        .current_dir(repo_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_hidden_tokio_command(&mut cmd);

    let mut child = cmd.spawn().map_err(|err| {
        AppError::io(
            format!("Nepodařilo se spustit `{npm_cmd} {}`.", npm_args.join(" ")),
            err,
        )
    })?;

    let pid = child.id();
    {
        let mut guard = active_build.lock().await;
        if let Some(handle) = guard.as_mut() {
            handle.pid = pid;
        }
    }

    log_sink("info", step_label);

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let sink_out = log_sink.clone();
    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                sink_out("build", &line);
            }
        }
    });

    let sink_err = log_sink.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                sink_err("warn", &line);
            }
        }
    });

    let status = child.wait().await.map_err(|err| {
        AppError::io("Chyba při čekání na dokončení npm příkazu.", err)
    })?;
    let _ = stdout_task.await;
    let _ = stderr_task.await;

    if cancelled_flag.load(Ordering::SeqCst) {
        return Err(AppError::new(
            "BUILD_CANCELLED",
            "Sestavení větve bylo zrušeno uživatelem.",
            "Cancelled by user",
        ));
    }

    if !status.success() {
        return Err(AppError::new(
            "BUILD_FAILED",
            format!(
                "Příkaz `npm {}` selhal (kód {}). Zkontrolujte panel logů.",
                npm_args.join(" "),
                status.code().unwrap_or(-1)
            ),
            format!("exit={status}"),
        ));
    }

    Ok(())
}

pub async fn start_branch_snapshot_build(
    app: AppHandle,
    app_data_dir: PathBuf,
    versions_root: PathBuf,
    branch: String,
    active_build: Arc<Mutex<Option<ActiveBuildHandle>>>,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    let valid_branch = validate_branch_name(&branch)?.to_string();
    platform::npm_executable()?;
    check_git_available()?;

    let mut guard = active_build.lock().await;
    if guard.is_some() {
        return Err(AppError::conflict(
            "Momentálně již probíhá jiný build.",
            "active_build is occupied",
        ));
    }

    let cancelled_flag = Arc::new(AtomicBool::new(false));
    *guard = Some(ActiveBuildHandle {
        pid: None,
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
            message: format!("Připravuji interní klon pro větev {valid_branch}…"),
        },
    );
    log_sink(
        "info",
        &format!("Zahájen build větve {valid_branch} v interní složce git-cache."),
    );

    tokio::spawn(async move {
        let result = execute_branch_build_pipeline(
            &app,
            &app_data_dir,
            &versions_root,
            &valid_branch,
            &active_build,
            &cancelled_flag,
            &log_sink,
        )
        .await;

        {
            let mut guard = active_build.lock().await;
            *guard = None;
        }

        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        match result {
            Ok(installed) => {
                let message = format!(
                    "Větev {} ({}) byla sestavena a uložena jako {}.",
                    valid_branch,
                    installed
                        .commit_sha
                        .as_deref()
                        .map(|s| &s[..7.min(s.len())])
                        .unwrap_or("commit"),
                    installed.id
                );
                log_sink("info", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(true),
                        cancelled: false,
                        exit_code: Some(0),
                        message,
                    },
                );
            }
            Err(err) => {
                let cancelled = was_cancelled || err.code == "BUILD_CANCELLED";
                log_sink(if cancelled { "warn" } else { "error" }, &err.message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(false),
                        cancelled,
                        exit_code: None,
                        message: err.message,
                    },
                );
            }
        }
    });

    Ok(())
}

async fn execute_branch_build_pipeline(
    app: &AppHandle,
    app_data_dir: &Path,
    versions_root: &Path,
    branch: &str,
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
    cancelled_flag: &Arc<AtomicBool>,
    log_sink: &Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<InstalledVersion, AppError> {
    let app_dir_owned = app_data_dir.to_path_buf();
    let branch_owned = branch.to_string();

    let (worktree_dir, sha, commit_msg, pkg_version, needs_npm_ci, lock_sha) =
        tokio::task::spawn_blocking(move || {
            let repo_dir = ensure_internal_repo_fetched(&app_dir_owned)?;
            let remote_ref = format!("refs/remotes/origin/{branch_owned}");
            let sha = run_git_checked(
                Some(&repo_dir),
                &["rev-parse", "--verify", "--", &remote_ref],
                "Nepodařilo se najít cílový commit větve.",
            )?;
            let commit_msg = run_git_checked(
                Some(&repo_dir),
                &["log", "-1", "--format=%s", "--", &sha],
                "Nepodařilo se přečíst zprávu commitu.",
            )
            .unwrap_or_default();

            let worktree_dir = git_cache_worktree_dir(&app_dir_owned);
            let _ = run_git_checked(
                Some(&repo_dir),
                &["worktree", "prune"],
                "Čištění starých worktree záznamů",
            );

            if !worktree_dir.join(".git").exists() {
                if worktree_dir.exists() {
                    let _ = fs::remove_dir_all(&worktree_dir);
                }
                let wt_str = worktree_dir.to_string_lossy().to_string();
                run_git_checked(
                    Some(&repo_dir),
                    &["worktree", "add", "--detach", "--", &wt_str, &sha],
                    "Nepodařilo se připravit pracovní strom git-cache\\build-worktree.",
                )?;
            } else {
                run_git_checked(
                    Some(&worktree_dir),
                    &["checkout", "--detach", "--force", "--", &sha],
                    "Nepodařilo se přepnout interní pracovní strom na cílový commit.",
                )?;
                run_git_checked(
                    Some(&worktree_dir),
                    &["clean", "-fdx", "-e", "node_modules", "-e", ".launcher-lock.sha256"],
                    "Nepodařilo se vyčistit interní pracovní strom před buildem.",
                )?;
            }

            let pkg_version = read_package_version_clean(&worktree_dir.join("package.json"));
            let lock_path = worktree_dir.join("package-lock.json");
            let lock_sha = if lock_path.is_file() {
                Some(compute_sha256_file(&lock_path)?)
            } else {
                None
            };

            let marker_path = worktree_dir.join(".launcher-lock.sha256");
            let existing_marker = fs::read_to_string(&marker_path).ok();
            let node_modules_exists = worktree_dir.join("node_modules").is_dir();
            let needs_npm_ci = !node_modules_exists
                || match (&lock_sha, &existing_marker) {
                    (Some(cur), Some(prev)) => cur.trim() != prev.trim(),
                    _ => true,
                };

            Ok::<_, AppError>((
                worktree_dir,
                sha,
                commit_msg,
                pkg_version,
                needs_npm_ci,
                lock_sha,
            ))
        })
        .await
        .map_err(|err| AppError::io("Příprava pracovního stromu selhala.", err))??;

    if cancelled_flag.load(Ordering::SeqCst) {
        return Err(AppError::new(
            "BUILD_CANCELLED",
            "Sestavení větve bylo zrušeno uživatelem.",
            "Cancelled before npm steps",
        ));
    }

    if needs_npm_ci {
        let _ = app.emit(
            "build-status",
            BuildStatusEvent {
                running: true,
                success: None,
                cancelled: false,
                exit_code: None,
                message: format!("Instaluji závislosti (`npm ci`) pro {branch}…"),
            },
        );
        run_cancellable_npm_step(
            &worktree_dir,
            &["ci"],
            active_build,
            cancelled_flag,
            log_sink,
            "Spouštím `npm.cmd ci` v interní cache…",
        )
        .await?;

        if let Some(hash) = &lock_sha {
            let _ = fs::write(worktree_dir.join(".launcher-lock.sha256"), hash.as_bytes());
        }
    } else {
        log_sink(
            "info",
            "Závislosti `node_modules` odpovídají package-lock.json — přeskakuji `npm ci`.",
        );
    }

    let _ = app.emit(
        "build-status",
        BuildStatusEvent {
            running: true,
            success: None,
            cancelled: false,
            exit_code: None,
            message: format!("Sestavuji {branch} (`npm run build`)…"),
        },
    );
    run_cancellable_npm_step(
        &worktree_dir,
        &["run", "build"],
        active_build,
        cancelled_flag,
        log_sink,
        &format!("Spouštím `npm.cmd run build` pro větev {branch}…"),
    )
    .await?;

    let versions_owned = versions_root.to_path_buf();
    let branch_owned = branch.to_string();
    tokio::task::spawn_blocking(move || {
        let dist_dir = worktree_dir.join("dist");
        let changelog_snapshot = read_bounded_changelog_snapshot(&worktree_dir);
        let short_sha: String = sha.chars().take(7).collect();
        let display_name = if branch_owned == "main" {
            format!("Main ({short_sha})")
        } else {
            format!("{} ({short_sha})", branch_owned)
        };
        let version_label = pkg_version.unwrap_or_else(|| branch_owned.clone());
        let id_hint = format!("{}-{short_sha}", branch_owned.replace('/', "-"));

        install_dist_dir_as_version(
            &dist_dir,
            &versions_owned,
            &id_hint,
            VersionInstallOptions {
                display_name: Some(display_name),
                version_label: Some(version_label),
                source: VersionSource::Branch,
                release_tag: None,
                asset_name: None,
                branch: Some(branch_owned),
                commit_sha: Some(sha),
                commit_message: if commit_msg.is_empty() {
                    None
                } else {
                    Some(commit_msg)
                },
                pinned: false,
                release_notes: None,
                changelog_snapshot,
            },
        )
    })
    .await
    .map_err(|err| AppError::io("Ukládání sestavené verze selhalo.", err))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_branch_names_strictly() {
        assert!(validate_branch_name("main").is_ok());
        assert!(validate_branch_name("dev/v0.21.0-survival-2").is_ok());
        assert!(validate_branch_name("dev/feature_1.2").is_ok());

        assert!(validate_branch_name("").is_err());
        assert!(validate_branch_name("-flag").is_err());
        assert!(validate_branch_name("dev/../main").is_err());
        assert!(validate_branch_name("dev\\main").is_err());
        assert!(validate_branch_name("dev main").is_err());
        assert!(validate_branch_name("dev;rm -rf").is_err());
        assert!(validate_branch_name("main@{1}").is_err());
    }

    #[test]
    fn parses_ls_remote_heads_and_sorts_main_first() {
        let sample = "\
4b2d5c1f847b1973c4dba46644421be6752472a8\trefs/heads/dev/v0.21.0-survival-2
725ce57a38dc193bc3f33a613315306edf4fa2e4\trefs/heads/main
aaaaaaaa11111111222222223333333344444444\trefs/heads/feature/unrelated
bbbbbbbb11111111222222223333333344444444\trefs/heads/dev/v0.20.0-world
";
        let list = parse_ls_remote_heads(sample);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].name, "main");
        assert!(list[0].is_main);
        assert_eq!(list[0].short_sha, "725ce57");
        assert_eq!(list[1].name, "dev/v0.21.0-survival-2");
        assert_eq!(list[2].name, "dev/v0.20.0-world");
    }

    #[test]
    fn parses_git_log_oneline_cleanly() {
        let log = "abc1234 feat: add oil rig\ndef5678 fix: terrain border\n\n";
        let items = parse_git_log_oneline(log, 10);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0],
            BranchCommitSummary {
                short_sha: "abc1234".to_string(),
                message: "feat: add oil rig".to_string()
            }
        );
        assert_eq!(items[1].short_sha, "def5678");
    }

    #[test]
    fn compares_semver_tags_for_launcher_update() {
        assert!(is_newer_semver("v0.2.1", "0.2.0"));
        assert!(is_newer_semver("v1.0.0", "0.2.0"));
        assert!(!is_newer_semver("v0.2.0", "0.2.0"));
        assert!(!is_newer_semver("v0.1.9", "0.2.0"));
    }

    #[test]
    fn compares_short_and_full_commit_shas_safely() {
        assert!(same_commit_sha(
            "725ce57a38dc",
            "725ce57a38dc193bc3f33a613315306edf4fa2e4"
        ));
        assert!(same_commit_sha(
            "725CE57A38DC193BC3F33A613315306EDF4FA2E4",
            "725ce57"
        ));
        assert!(!same_commit_sha(
            "4b2d5c1f847b",
            "725ce57a38dc193bc3f33a613315306edf4fa2e4"
        ));
        assert!(!same_commit_sha("abc", "abc1234"));
    }
}
