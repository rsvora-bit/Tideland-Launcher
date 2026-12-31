use crate::config::{is_safe_branch_name, LauncherConfig};
use crate::dev_mode::{stream_pipe_lossy, ActiveBuildHandle, BuildStatusEvent};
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
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::process::Command as TokioCommand;
use tokio::sync::Mutex;

const TIDELAND_REMOTE_URL: &str = "https://github.com/rsvora-bit/Tideland.git";
const LAUNCHER_RELEASES_URL: &str =
    "https://api.github.com/repos/rsvora-bit/Tideland-Launcher/releases?per_page=30";
/// Editions share one release list, so an update must contain an installer for this system.
const LAUNCHER_INSTALLER_SUFFIXES: &[&str] = if cfg!(target_os = "macos") {
    &[".dmg"]
} else {
    &[".exe", ".msi"]
};
const RELEASES_CACHE_TTL: Duration = Duration::from_secs(180);
const CI_CACHE_TTL: Duration = Duration::from_secs(300);
const LAUNCHER_UPDATE_TTL: Duration = Duration::from_secs(600);
const MAX_CHANGELOG_SNAPSHOT_BYTES: usize = 256 * 1024;
const GIT_LS_REMOTE_TIMEOUT: Duration = Duration::from_secs(15);
/// A transfer may take as long as it needs. It ends when nothing has arrived for this long.
const GIT_STALL_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 180 });
/// Git itself gives up a connection that has been silent for this many seconds.
const GIT_SILENT_CONNECTION_SECS: &str = "60";
const GIT_LOCAL_TIMEOUT: Duration = Duration::from_secs(30);

static SHARED_HTTP_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

pub(crate) fn shared_http_client() -> Result<&'static reqwest::Client, AppError> {
    let entry = SHARED_HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(10))
            .user_agent(LAUNCHER_USER_AGENT)
            .build()
            .map_err(|err| err.to_string())
    });
    entry.as_ref().map_err(|msg| {
        AppError::network(
            "Nepodařilo se inicializovat sdíleného HTTP klienta.",
            msg.clone(),
        )
    })
}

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
    pub release_notes: String,
    pub installer_url: String,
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
    pub launcher_update_checked: bool,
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
struct ApiLauncherRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiLauncherAsset>,
}

#[derive(Debug, Deserialize)]
struct ApiLauncherAsset {
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

fn newest_installable_release(
    releases: Vec<ApiLauncherRelease>,
    suffixes: &[&str],
) -> Option<ApiLauncherRelease> {
    releases
        .into_iter()
        .filter(|rel| !rel.draft && !rel.prerelease)
        .filter(|rel| {
            rel.assets.iter().any(|asset| {
                let name = asset.name.to_ascii_lowercase();
                suffixes.iter().any(|suffix| name.ends_with(suffix))
            })
        })
        .reduce(|best, rel| {
            if is_newer_semver(&rel.tag_name, &best.tag_name) {
                rel
            } else {
                best
            }
        })
}

fn is_launcher_asset_eligible(name: &str, suffixes: &[&str], require_x64: bool) -> bool {
    let normalized = name.to_ascii_lowercase();
    suffixes.iter().any(|suffix| normalized.ends_with(suffix))
        && (!require_x64 || normalized.contains("x64") || normalized.contains("x86_64"))
}

pub fn is_safe_tag_name(tag: &str) -> bool {
    let t = tag.trim();
    !t.is_empty()
        && t.len() <= 128
        && !t.starts_with('-')
        && !t.starts_with('.')
        && !t.ends_with('.')
        && !t.contains("..")
        && !t.contains('\\')
        && !t.contains(':')
        && !t.contains('\0')
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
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
    if !platform::git_ready() {
        return Err(AppError::not_found(
            platform::GIT_MISSING_MESSAGE,
            "git or the Xcode Command Line Tools are not installed",
        ));
    }
    let mut cmd = Command::new("git");
    cmd.arg("--version").stdin(Stdio::null());
    platform::configure_git_std_command(&mut cmd);
    let output = platform::output_guarded(&mut cmd).map_err(|err| {
        AppError::not_found(
            platform::GIT_MISSING_MESSAGE,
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
        if !is_safe_commit_sha(sha) {
            continue;
        }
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

/// Commits between two builds. It reads the internal clone only and never the network.
pub fn commits_between(app_data_dir: &Path, old: &str, new: &str) -> Result<Vec<BranchCommitSummary>, AppError> {
    let repo = git_cache_repo_dir(app_data_dir);
    if !repo.is_dir() || !is_safe_commit_sha(old) || !is_safe_commit_sha(new) || same_commit_sha(old, new) {
        return Ok(Vec::new());
    }
    let range = format!("{old}..{new}");
    run_git_checked(Some(&repo), &["log", "--oneline", "--no-merges", "-n", "30", &range, "--"], "Čtení změn od posledního hraní")
        .map(|out| parse_git_log_oneline(&out, 30))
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

struct GitRawOutput {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

/// When a running command ends without its own doing.
#[derive(Clone, Copy)]
enum GitLimit<'a> {
    /// This long after the start.
    Total(Duration),
    /// This long after its last sign of life: output, or growth of the packs in this folder.
    Stalled(Duration, Option<&'a Path>),
}

/// Bytes in the packs of a repository. Files of a partial clone arrive without any output, but their pack grows.
/// Each file is asked by its path: the listing of a folder on Windows keeps the old size of a file still being written.
fn pack_bytes(git_dir: &Path) -> u64 {
    fs::read_dir(git_dir.join("objects").join("pack"))
        .map(|entries| entries.flatten().filter_map(|entry| fs::metadata(entry.path()).ok()).map(|meta| meta.len()).sum())
        .unwrap_or(0)
}

fn read_all_pipe(mut pipe: impl Read, heard: &AtomicU64) -> Vec<u8> {
    let mut result = Vec::new();
    let mut buf = [0u8; 4096];
    while let Ok(n @ 1..) = pipe.read(&mut buf) {
        heard.fetch_add(n as u64, Ordering::Relaxed);
        result.extend_from_slice(&buf[..n]);
    }
    result
}

fn stalled_message(context_msg: &str) -> String {
    format!("{context_msg} Stahování se zastavilo a nepřicházejí žádná data. Zkontrolujte připojení a zkuste to znovu.")
}

fn run_command_with_timeout(
    cmd: Command,
    timeout: Duration,
    error_code: &'static str,
    context_msg: &str,
) -> Result<GitRawOutput, AppError> {
    run_command_with_progress(cmd, GitLimit::Total(timeout), error_code, context_msg, None)
}

// Git writes progress to stderr using carriage returns when --progress is set.
fn read_progress_pipe(mut pipe: impl Read, progress: Option<Arc<dyn Fn(&str) + Send + Sync>>, heard: &AtomicU64) -> Vec<u8> {
    let mut result = Vec::new();
    let mut line = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = match pipe.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        heard.fetch_add(n as u64, Ordering::Relaxed);
        result.extend_from_slice(&buf[..n]);
        for &b in &buf[..n] {
            if b == b'\r' || b == b'\n' {
                if let Some(ref callback) = progress {
                    let text = String::from_utf8_lossy(&line);
                    if text.starts_with("Receiving objects:") || text.starts_with("Resolving deltas:") {
                        callback(&text);
                    }
                }
                line.clear();
            } else {
                line.push(b);
            }
        }
    }
    result
}

fn run_command_with_progress(
    mut cmd: Command,
    limit: GitLimit,
    error_code: &'static str,
    context_msg: &str,
    progress: Option<Arc<dyn Fn(&str) + Send + Sync>>,
) -> Result<GitRawOutput, AppError> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    platform::configure_git_std_command(&mut cmd);

    let mut child = platform::spawn_guarded(&mut cmd).map_err(|err| {
        if error_code == "NETWORK_ERROR" {
            AppError::network(context_msg, err.to_string())
        } else {
            AppError::io(context_msg, err)
        }
    })?;

    let pid = child.id();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let heard = Arc::new(AtomicU64::new(0));
    let (heard_out, heard_err) = (heard.clone(), heard.clone());
    let stdout_handle = std::thread::spawn(move || stdout_pipe.map(|pipe| read_all_pipe(pipe, &heard_out)).unwrap_or_default());
    let stderr_handle = std::thread::spawn(move || stderr_pipe.map(|pipe| read_progress_pipe(pipe, progress, &heard_err)).unwrap_or_default());

    let start = Instant::now();
    let mut alive = (start, 0, 0);
    let mut looked = start;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                let (over, message, technical) = match limit {
                    GitLimit::Total(timeout) => (
                        start.elapsed() >= timeout,
                        format!("{context_msg} Operace překročila časový limit ({} s).", timeout.as_secs()),
                        format!("git command timed out after {}s", timeout.as_secs()),
                    ),
                    GitLimit::Stalled(quiet, git_dir) => {
                        // The folder is read twice a second at most.
                        let packs = if looked.elapsed() >= Duration::from_millis(500) {
                            looked = Instant::now();
                            git_dir.map_or(0, pack_bytes)
                        } else {
                            alive.2
                        };
                        let output = heard.load(Ordering::Relaxed);
                        if (output, packs) != (alive.1, alive.2) {
                            alive = (Instant::now(), output, packs);
                        }
                        (alive.0.elapsed() >= quiet, stalled_message(context_msg), format!("git showed no progress for {}s", quiet.as_secs()))
                    }
                };
                if over {
                    let _ = platform::kill_process_tree(pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    return Err(AppError::new("TIMEOUT", message, technical));
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(err) => {
                let _ = platform::kill_process_tree(pid);
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_handle.join();
                let _ = stderr_handle.join();
                return Err(AppError::io(context_msg, err));
            }
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    Ok(GitRawOutput {
        status,
        stdout,
        stderr,
    })
}

pub fn list_remote_branches() -> Result<Vec<RemoteBranchInfo>, AppError> {
    check_git_available()?;
    let mut cmd = Command::new("git");
    cmd.args(["ls-remote", "--heads", "--", TIDELAND_REMOTE_URL]);

    let output = run_command_with_timeout(
        cmd,
        GIT_LS_REMOTE_TIMEOUT,
        "NETWORK_ERROR",
        "Nepodařilo se načíst seznam větví z GitHubu (rsvora-bit/Tideland).",
    )?;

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
    run_git_checked_with_progress(repo_dir, args, context_msg, GitLimit::Total(GIT_LOCAL_TIMEOUT), None)
}

fn run_git_checked_with_progress(
    repo_dir: Option<&Path>,
    args: &[&str],
    context_msg: &str,
    limit: GitLimit,
    progress: Option<Arc<dyn Fn(&str) + Send + Sync>>,
) -> Result<String, AppError> {
    let mut cmd = Command::new("git");
    // Below one byte a second a connection is dead, however slow the line is.
    cmd.env("GIT_HTTP_LOW_SPEED_LIMIT", "1").env("GIT_HTTP_LOW_SPEED_TIME", GIT_SILENT_CONNECTION_SECS);
    if let Some(dir) = repo_dir {
        cmd.arg("-C").arg(dir);
    }
    cmd.args(args);

    let output = run_command_with_progress(cmd, limit, "GIT_ERROR", context_msg, progress)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.contains("Operation too slow") {
            return Err(AppError::new("TIMEOUT", stalled_message(context_msg), stderr));
        }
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
    ensure_internal_repo_fetched_with_progress(app_data_dir, None)
}

fn ensure_internal_repo_fetched_with_progress(app_data_dir: &Path, progress: Option<Arc<dyn Fn(&str) + Send + Sync>>) -> Result<PathBuf, AppError> {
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
        let cloned = run_git_checked_with_progress(
            None,
            &[
                "clone",
                "--progress",
                "--filter=blob:none",
                "--no-checkout",
                "--",
                TIDELAND_REMOTE_URL,
                &repo_str,
            ],
            "Nepodařilo se vytvořit interní git cache pro Tideland.",
            GitLimit::Stalled(GIT_STALL_TIMEOUT, Some(&repo_dir.join(".git"))),
            progress.clone(),
        );
        if let Err(err) = cloned {
            // Half a clone must not pass for a whole one the next time.
            let _ = fs::remove_dir_all(&repo_dir);
            return Err(err);
        }
    }

    run_git_checked_with_progress(
        Some(&repo_dir),
        &["fetch", "--progress", "--prune", "origin"],
        "Nepodařilo se stáhnout aktualizace větví z GitHubu.",
        GitLimit::Stalled(GIT_STALL_TIMEOUT, Some(&repo_dir.join(".git"))),
        progress,
    )?;

    Ok(repo_dir)
}

/// Puts the files of a commit into the folder where it is built. The clone holds no files,
/// so this is where most of the download happens.
fn prepare_worktree(app_data_dir: &Path, repo_dir: &Path, sha: &str) -> Result<PathBuf, AppError> {
    let worktree_dir = git_cache_worktree_dir(app_data_dir);
    let git_dir = repo_dir.join(".git");
    let limit = GitLimit::Stalled(GIT_STALL_TIMEOUT, Some(&git_dir));
    let _ = run_git_checked(Some(repo_dir), &["worktree", "prune"], "Čištění starých worktree záznamů");
    if !worktree_dir.join(".git").exists() {
        if worktree_dir.exists() {
            let _ = fs::remove_dir_all(&worktree_dir);
        }
        let wt_str = worktree_dir.to_string_lossy().to_string();
        run_git_checked(
            Some(repo_dir),
            &["worktree", "add", "--no-checkout", "--detach", "--", &wt_str, sha],
            "Nepodařilo se připravit pracovní strom git-cache\\build-worktree.",
        )?;
    }
    let checked_out = run_git_checked_with_progress(
        Some(&worktree_dir),
        &["checkout", "--progress", "--detach", "--force", sha, "--"],
        "Nepodařilo se stáhnout soubory vybrané verze.",
        limit,
        None,
    );
    if let Err(err) = checked_out {
        // Git that was ended leaves its lock behind, and the next attempt would fail on it.
        if err.code == "TIMEOUT" {
            if let Ok(lock) = run_git_checked(Some(&worktree_dir), &["rev-parse", "--git-path", "index.lock"], "Zámek pracovního stromu") {
                let _ = fs::remove_file(worktree_dir.join(lock));
            }
        }
        return Err(err);
    }
    run_git_checked_with_progress(
        Some(&worktree_dir),
        &["clean", "-fdx", "-e", "node_modules", "-e", ".launcher-lock.sha256"],
        "Nepodařilo se vyčistit pracovní strom před buildem.",
        limit,
        None,
    )?;
    Ok(worktree_dir)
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
    let text = crate::changelog::read_bounded_utf8_safe(&path, MAX_CHANGELOG_SNAPSHOT_BYTES).ok()?;
    Some(text.trim_start_matches('\u{FEFF}').to_owned())
}

pub async fn check_updates(
    app_data_dir: &Path,
    config: &LauncherConfig,
    installed: &[InstalledVersion],
    caches: &UpdateCaches,
    force: bool,
    check_launcher_update: bool,
) -> UpdateCheckResult {
    let checked_at = chrono::Local::now().format("%H:%M:%S").to_string();

    let app_dir_owned = app_data_dir.to_path_buf();
    let tracked = config.tracked_branches.clone();
    let auto_dev = config.auto_track_latest_dev;
    let installed_owned = installed.to_vec();

    let git_future = tokio::task::spawn_blocking(
        move || -> Result<(Vec<RemoteBranchInfo>, Vec<BranchUpdateInfo>, Option<String>), AppError> {
            let remote_branches = list_remote_branches()?;
            let mut effective_branches: Vec<String> = tracked
                .into_iter()
                .filter(|b| is_safe_branch_name(b))
                .collect();

            if auto_dev && !effective_branches.iter().any(|b| b.starts_with("dev/")) {
                if let Some(first_dev) = remote_branches.iter().find(|b| b.name.starts_with("dev/"))
                {
                    effective_branches.push(first_dev.name.clone());
                }
            }
            if effective_branches.is_empty() {
                effective_branches.push("main".to_string());
            }

            let (repo_dir, fetch_error) = match ensure_internal_repo_fetched(&app_dir_owned) {
                Ok(dir) => (Some(dir), None),
                Err(err) => (
                    None,
                    Some(format!(
                        "{} ({})",
                        err.message,
                        err.detail
                    )),
                ),
            };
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
                                    &["log", "--oneline", "-n", "15", &range, "--"],
                                    "Čtení nových commitů",
                                ) {
                                    new_commits = parse_git_log_oneline(&log_out, 15);
                                    if let Ok(count_out) = run_git_checked(
                                        Some(repo),
                                        &["rev-list", "--count", &range, "--"],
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
                            &["log", "--oneline", "-n", "5", &target_ref, "--"],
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

            Ok((remote_branches, updates, fetch_error))
        },
    );

    let (git_available, git_error, remote_branches, mut branch_updates) = match git_future.await {
        Ok(Ok((branches, updates, fetch_error))) => (true, fetch_error, branches, updates),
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
    let (launcher_update, launcher_update_checked) = if check_launcher_update {
        fetch_launcher_update_cached(caches, force).await
    } else {
        (None, false)
    };

    UpdateCheckResult {
        checked_at,
        git_available,
        git_error,
        remote_branches,
        branch_updates,
        releases,
        releases_error,
        launcher_update,
        launcher_update_checked,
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
    let client = shared_http_client().ok()?;

    let status_val = match client
        .get(url)
        .timeout(Duration::from_secs(6))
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
            Some(
                "failure"
                    | "timed_out"
                    | "action_required"
                    | "cancelled"
                    | "startup_failure"
                    | "stale"
            )
        )
    });

    let skipped_count = runs
        .iter()
        .filter(|r| r.conclusion.as_deref() == Some("skipped"))
        .count();
    let non_skipped_total = runs.len().saturating_sub(skipped_count);
    let passed_count = runs
        .iter()
        .filter(|r| r.status == "completed" && r.conclusion.as_deref() == Some("success"))
        .count();

    if has_failure {
        let suffix = if non_skipped_total > 0 {
            format!(" ({passed_count}/{non_skipped_total})")
        } else {
            String::new()
        };
        Some(CiCheckStatus {
            state: "failure".to_string(),
            summary: format!("CI hlásí selhání{suffix}"),
        })
    } else if has_pending {
        Some(CiCheckStatus {
            state: "pending".to_string(),
            summary: format!("CI právě běží ({passed_count}/{non_skipped_total})"),
        })
    } else if non_skipped_total == 0 {
        Some(CiCheckStatus {
            state: "neutral".to_string(),
            summary: format!("CI přeskočeno (0/{})", runs.len()),
        })
    } else if passed_count == non_skipped_total {
        Some(CiCheckStatus {
            state: "success".to_string(),
            summary: format!("CI prošlo ({passed_count}/{non_skipped_total})"),
        })
    } else {
        Some(CiCheckStatus {
            state: "neutral".to_string(),
            summary: format!("CI dokončeno ({passed_count}/{non_skipped_total})"),
        })
    }
}

async fn fetch_launcher_update_cached(
    caches: &UpdateCaches,
    force: bool,
) -> (Option<LauncherUpdateInfo>, bool) {
    if !force {
        let guard = caches.launcher_release.lock().await;
        if let Some((ts, cached)) = guard.as_ref() {
            if ts.elapsed() < LAUNCHER_UPDATE_TTL {
                return (cached.clone(), true);
            }
        }
    }

    let Ok(client) = shared_http_client() else {
        return (None, false);
    };

    let (info, checked) = match client
        .get(LAUNCHER_RELEASES_URL)
        .timeout(Duration::from_secs(5))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            match resp.json::<Vec<ApiLauncherRelease>>().await {
                Ok(releases) => {
                    let info = newest_installable_release(releases, LAUNCHER_INSTALLER_SUFFIXES)
                        .and_then(|rel| {
                            let installer = rel.assets.iter().find(|asset| {
                                is_launcher_asset_eligible(
                                    &asset.name,
                                    LAUNCHER_INSTALLER_SUFFIXES,
                                    cfg!(target_os = "windows"),
                                )
                            })?;
                            if !installer.browser_download_url.starts_with(
                                "https://github.com/rsvora-bit/Tideland-Launcher/releases/download/",
                            ) {
                                return None;
                            }
                            let update_available =
                                is_newer_semver(&rel.tag_name, platform::LAUNCHER_VERSION);
                            Some(LauncherUpdateInfo {
                                latest_tag: rel.tag_name,
                                html_url: rel.html_url,
                                update_available,
                                release_notes: rel.body.unwrap_or_default(),
                                installer_url: installer.browser_download_url.clone(),
                            })
                        });
                    (info, true)
                }
                Err(_) => (None, false),
            }
        }
        _ => (None, false),
    };

    if checked {
        let mut guard = caches.launcher_release.lock().await;
        *guard = Some((Instant::now(), info.clone()));
    }
    (info, checked)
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

    let mut child = platform::spawn_tokio_guarded(&mut cmd).map_err(|err| {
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
            stream_pipe_lossy(out, "build", sink_out).await;
        }
    });

    let sink_err = log_sink.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            stream_pipe_lossy(err, "warn", sink_err).await;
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

pub struct BranchBuildContext {
    pub app_data_dir: PathBuf,
    pub config_path: PathBuf,
    pub config_mutex: Arc<std::sync::Mutex<LauncherConfig>>,
    pub server_mutex: Arc<Mutex<Option<crate::server::ServerHandle>>>,
    pub versions_root: PathBuf,
    pub active_build: Arc<Mutex<Option<ActiveBuildHandle>>>,
    pub storage_cache: Arc<std::sync::Mutex<Option<crate::versions::DetailedStorageSizes>>>,
    pub force_npm_ci: bool,
    pub replace_slot_id: Option<String>,
}

fn emit_branch_step(
    app: &AppHandle,
    step: u8,
    phase: &str,
    started_at_ms: u64,
    estimated_total_sec: u32,
    message: String,
) {
    let _ = app.emit(
        "build-status",
        BuildStatusEvent {
            running: true,
            success: None,
            cancelled: false,
            exit_code: None,
            message,
            step: Some(step),
            total_steps: Some(4),
            phase: Some(phase.to_string()),
            started_at_ms: Some(started_at_ms),
            estimated_total_sec: Some(estimated_total_sec),
            installed_version_id: None,
            installed_version_name: None,
            percent: match step {
                1 => Some(15),
                2 => Some(45),
                3 => Some(75),
                4 => Some(95),
                _ => None,
            },
        },
    );
}

pub async fn start_branch_snapshot_build(
    app: AppHandle,
    ctx: BranchBuildContext,
    branch: String,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    let valid_branch = validate_branch_name(&branch)?.to_string();
    platform::npm_executable()?;
    check_git_available()?;
    crate::versions::check_free_disk_space_for_build(&ctx.app_data_dir)?;

    let mut guard = ctx.active_build.lock().await;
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

    let started_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let (est_ci, est_build, auto_activate, replace_same_commit, keep_only_latest) = ctx
        .config_mutex
        .lock()
        .map(|c| {
            (
                c.last_npm_ci_sec.unwrap_or(20),
                c.last_npm_build_sec.unwrap_or(12),
                c.auto_activate_updated_build,
                c.replace_same_commit_slot,
                c.may_remove_old_builds(),
            )
        })
        .unwrap_or((20, 12, true, true, false));
    let estimated_total_sec = 4 + est_ci.min(180) + est_build.min(180);

    emit_branch_step(
        &app,
        1,
        "git",
        started_at_ms,
        estimated_total_sec,
        format!("1/4 Git: stahuji a připravuji větev {valid_branch}…"),
    );
    log_sink(
        "info",
        &format!("Zahájen build větve {valid_branch} v interní složce git-cache."),
    );

    let force_npm_ci = ctx.force_npm_ci;
    let replace_slot_id = ctx.replace_slot_id.clone();

    tokio::spawn(async move {
        let result = execute_branch_build_pipeline(
            &app,
            &ctx.app_data_dir,
            &ctx.versions_root,
            &valid_branch,
            &ctx.active_build,
            &ctx.server_mutex,
            &cancelled_flag,
            &log_sink,
            started_at_ms,
            estimated_total_sec,
            force_npm_ci,
            replace_slot_id,
            replace_same_commit,
            keep_only_latest,
        )
        .await;

        {
            let mut guard = ctx.active_build.lock().await;
            *guard = None;
        }

        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        if let Ok(mut cache_guard) = ctx.storage_cache.lock() {
            *cache_guard = None;
        }
        match result {
            Ok((installed, npm_ci_sec, npm_build_sec)) => {
                let mut should_stop_server = false;
                if let Ok(mut cfg_guard) = ctx.config_mutex.lock() {
                    if let Some(ci_s) = npm_ci_sec {
                        cfg_guard.last_npm_ci_sec = Some(ci_s);
                    }
                    cfg_guard.last_npm_build_sec = Some(npm_build_sec);
                    if auto_activate {
                        let next_source = format!("version:{}", installed.id);
                        if cfg_guard.active_source != next_source {
                            cfg_guard.active_source = next_source;
                            should_stop_server = true;
                        }
                    }
                    let _ = crate::config::save_config_atomic(&ctx.config_path, &cfg_guard);
                }

                if should_stop_server {
                    let mut srv_guard = ctx.server_mutex.lock().await;
                    if let Some(handle) = srv_guard.take() {
                        let old_port = handle.port;
                        handle.stop().await;
                        log_sink(
                            "info",
                            &format!(
                                "Server na portu {old_port} zastaven kvůli automatické aktivaci {}.",
                                installed.id
                            ),
                        );
                    }
                }

                if keep_only_latest {
                    let cleanup_result = {
                        let srv_guard = ctx.server_mutex.lock().await;
                        let active_root = srv_guard.as_ref().map(|server| server.root_dir.clone());
                        let versions_root = ctx.versions_root.clone();
                        let selected_id = ctx
                            .config_mutex
                            .lock()
                            .ok()
                            .and_then(|cfg| cfg.active_source.strip_prefix("version:").map(str::to_string));
                        let mut preserve_ids = vec![installed.id.clone()];
                        if let Some(selected_id) = selected_id {
                            if !preserve_ids.contains(&selected_id) {
                                preserve_ids.push(selected_id);
                            }
                        }
                        tokio::task::spawn_blocking(move || {
                            crate::versions::cleanup_obsolete_branch_versions(
                                &versions_root,
                                &preserve_ids,
                                active_root.as_deref(),
                                None,
                            )
                        })
                        .await
                    };
                    match cleanup_result {
                        Ok(Ok(removed)) if removed.deleted_count > 0 => log_sink(
                            "info",
                            &format!(
                                "Odstraněno {} starších nepřipnutých instalací sledovaných větví.",
                                removed.deleted_count
                            ),
                        ),
                        Ok(Ok(_)) => {}
                        Ok(Err(err)) => log_sink(
                            "warn",
                            &format!("Úklid starších instalací se nezdařil: {}", err.message),
                        ),
                        Err(err) => log_sink(
                            "warn",
                            &format!("Úklid starších instalací se nezdařil: {err}"),
                        ),
                    }
                }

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
                        step: Some(4),
                        total_steps: Some(4),
                        phase: Some("install".to_string()),
                        started_at_ms: Some(started_at_ms),
                        estimated_total_sec: Some(estimated_total_sec),
                        installed_version_id: Some(installed.id.clone()),
                        installed_version_name: Some(installed.name.clone()),
                        percent: Some(100),
                    },
                );
            }
            Err(err) => {
                let cancelled = was_cancelled || err.code == "BUILD_CANCELLED";
                log_sink(if cancelled { "warn" } else { "error" }, &err.message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(false), cancelled, None, err.message),
                );
            }
        }
    });

    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn start_tag_snapshot_build(
    app: AppHandle,
    ctx: BranchBuildContext,
    tag: String,
    release_name: String,
    release_notes: Option<String>,
    log_sink: Arc<dyn Fn(&str, &str) + Send + Sync>,
) -> Result<(), AppError> {
    let valid_tag = tag.trim().to_string();
    if !is_safe_tag_name(&valid_tag) {
        return Err(AppError::invalid_input(
            format!("Neplatný název release tagu '{valid_tag}'."),
            format!("Rejected tag name: {valid_tag}"),
        ));
    }
    platform::npm_executable()?;
    check_git_available()?;
    crate::versions::check_free_disk_space_for_build(&ctx.app_data_dir)?;

    let mut guard = ctx.active_build.lock().await;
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

    let started_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let (est_ci, est_build, auto_activate) = ctx
        .config_mutex
        .lock()
        .map(|c| {
            (
                c.last_npm_ci_sec.unwrap_or(20),
                c.last_npm_build_sec.unwrap_or(12),
                c.auto_activate_updated_build,
            )
        })
        .unwrap_or((20, 12, true));
    let estimated_total_sec = 4 + est_ci.min(180) + est_build.min(180);

    emit_branch_step(
        &app,
        1,
        "git",
        started_at_ms,
        estimated_total_sec,
        format!("1/4 Git: stahuji a připravuji tag {valid_tag}…"),
    );
    log_sink(
        "info",
        &format!("Zahájen build release tagu {valid_tag} v interní složce git-cache."),
    );

    tokio::spawn(async move {
        let result = async {
            let app_dir_owned = ctx.app_data_dir.clone();
            let tag_owned = valid_tag.clone();

            let (worktree_dir, sha, commit_msg, commit_date, needs_npm_ci, lock_sha) =
                tokio::task::spawn_blocking(move || {
                    let repo_dir = ensure_internal_repo_fetched(&app_dir_owned)?;
                    run_git_checked_with_progress(
                        Some(&repo_dir),
                        &["fetch", "--progress", "--tags", "origin"],
                        "Nepodařilo se stáhnout release tagy z GitHubu.",
                        GitLimit::Stalled(GIT_STALL_TIMEOUT, Some(&repo_dir.join(".git"))),
                        None,
                    )?;
                    let tag_ref = format!("refs/tags/{tag_owned}^{{commit}}");
                    let sha = run_git_checked(
                        Some(&repo_dir),
                        &["rev-parse", "--verify", "--end-of-options", &tag_ref],
                        "Nepodařilo se najít commit pro vybraný release tag.",
                    )?;
                    let commit_msg = run_git_checked(
                        Some(&repo_dir),
                        &["log", "-1", "--format=%s", &sha, "--"],
                        "Nepodařilo se přečíst zprávu commitu.",
                    )?;
                    let commit_date = run_git_checked(
                        Some(&repo_dir),
                        &["log", "-1", "--format=%cd", "--date=format:%Y-%m-%d %H:%M", &sha, "--"],
                        "Nepodařilo se přečíst datum commitu.",
                    )
                    .ok()
                    .filter(|s| !s.is_empty());

                    let worktree_dir = prepare_worktree(&app_dir_owned, &repo_dir, &sha)?;

                    let lock_path = worktree_dir.join("package-lock.json");
                    let lock_sha = if lock_path.is_file() {
                        Some(compute_sha256_file(&lock_path)?)
                    } else {
                        None
                    };
                    let marker_path = worktree_dir.join(".launcher-lock.sha256");
                    let existing_marker = fs::read_to_string(&marker_path).ok();
                    let needs_npm_ci = !worktree_dir.join("node_modules").is_dir()
                        || match (&lock_sha, &existing_marker) {
                            (Some(cur), Some(prev)) => cur.trim() != prev.trim(),
                            _ => true,
                        };

                    Ok::<_, AppError>((worktree_dir, sha, commit_msg, commit_date, needs_npm_ci, lock_sha))
                })
                .await
                .map_err(|err| AppError::io("Příprava pracovního stromu pro tag selhala.", err))??;

            let npm_ci_sec = if needs_npm_ci {
                emit_branch_step(
                    &app,
                    2,
                    "deps",
                    started_at_ms,
                    estimated_total_sec,
                    format!("2/4 Závislosti: instaluji balíčky (`npm ci`) pro {valid_tag}…"),
                );
                let ci_start = Instant::now();
                run_cancellable_npm_step(
                    &worktree_dir,
                    &["ci"],
                    &ctx.active_build,
                    &cancelled_flag,
                    &log_sink,
                    &format!("Spouštím `{} ci` v interní cache…", platform::NPM_DISPLAY_NAME),
                )
                .await?;
                if let Some(hash) = &lock_sha {
                    let _ = fs::write(worktree_dir.join(".launcher-lock.sha256"), hash.as_bytes());
                }
                Some(ci_start.elapsed().as_secs().max(1) as u32)
            } else {
                None
            };

            emit_branch_step(
                &app,
                3,
                "build",
                started_at_ms,
                estimated_total_sec,
                format!("3/4 Build: sestavuji {valid_tag} (`npm run build`)…"),
            );
            let build_start = Instant::now();
            run_cancellable_npm_step(
                &worktree_dir,
                &["run", "build"],
                &ctx.active_build,
                &cancelled_flag,
                &log_sink,
                &format!("Spouštím `{} run build` pro tag {valid_tag}…", platform::NPM_DISPLAY_NAME),
            )
            .await?;
            let npm_build_sec = build_start.elapsed().as_secs().max(1) as u32;

            emit_branch_step(
                &app,
                4,
                "install",
                started_at_ms,
                estimated_total_sec,
                format!("4/4 Ukládám release {valid_tag} do knihovny…"),
            );

            let versions_owned = ctx.versions_root.clone();
            let tag_for_install = valid_tag.clone();
            let rel_name = if release_name.trim().is_empty() {
                valid_tag.clone()
            } else {
                release_name
            };
            let installed = tokio::task::spawn_blocking(move || {
                let dist_dir = worktree_dir.join("dist");
                let changelog_snapshot = read_bounded_changelog_snapshot(&worktree_dir);
                install_dist_dir_as_version(
                    &dist_dir,
                    &versions_owned,
                    &tag_for_install,
                    VersionInstallOptions {
                        display_name: Some(rel_name),
                        version_label: Some(tag_for_install.clone()),
                        source: VersionSource::Github,
                        release_tag: Some(tag_for_install.clone()),
                        asset_name: None,
                        branch: None,
                        commit_sha: Some(sha),
                        commit_message: if commit_msg.is_empty() { None } else { Some(commit_msg) },
                        commit_date,
                        pinned: false,
                        release_notes,
                        changelog_snapshot,
                        sha256: None,
                        checksum_status: None,
                    },
                )
            })
            .await
            .map_err(|err| AppError::io("Ukládání release buildu selhalo.", err))??;

            Ok::<_, AppError>((installed, npm_ci_sec, npm_build_sec))
        }
        .await;

        {
            let mut guard = ctx.active_build.lock().await;
            *guard = None;
        }
        let was_cancelled = cancelled_flag.load(Ordering::SeqCst);
        if let Ok(mut cache_guard) = ctx.storage_cache.lock() {
            *cache_guard = None;
        }

        match result {
            Ok((installed, npm_ci_sec, npm_build_sec)) => {
                let mut should_stop_server = false;
                if let Ok(mut cfg_guard) = ctx.config_mutex.lock() {
                    if let Some(ci_s) = npm_ci_sec {
                        cfg_guard.last_npm_ci_sec = Some(ci_s);
                    }
                    cfg_guard.last_npm_build_sec = Some(npm_build_sec);
                    if auto_activate {
                        let next_source = format!("version:{}", installed.id);
                        if cfg_guard.active_source != next_source {
                            cfg_guard.active_source = next_source;
                            should_stop_server = true;
                        }
                    }
                    let _ = crate::config::save_config_atomic(&ctx.config_path, &cfg_guard);
                }
                if should_stop_server {
                    let mut srv_guard = ctx.server_mutex.lock().await;
                    if let Some(handle) = srv_guard.take() {
                        handle.stop().await;
                    }
                }
                let message = format!("Release {valid_tag} byl sestaven a uložen jako {}.", installed.id);
                log_sink("info", &message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent {
                        running: false,
                        success: Some(true),
                        cancelled: false,
                        exit_code: Some(0),
                        message,
                        step: Some(4),
                        total_steps: Some(4),
                        phase: Some("install".to_string()),
                        started_at_ms: Some(started_at_ms),
                        estimated_total_sec: Some(estimated_total_sec),
                        installed_version_id: Some(installed.id),
                        installed_version_name: Some(installed.name),
                        percent: Some(100),
                    },
                );
            }
            Err(err) => {
                let cancelled = was_cancelled || err.code == "BUILD_CANCELLED";
                log_sink(if cancelled { "warn" } else { "error" }, &err.message);
                let _ = app.emit(
                    "build-status",
                    BuildStatusEvent::simple(false, Some(false), cancelled, None, err.message),
                );
            }
        }
    });

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn execute_branch_build_pipeline(
    app: &AppHandle,
    app_data_dir: &Path,
    versions_root: &Path,
    branch: &str,
    active_build: &Arc<Mutex<Option<ActiveBuildHandle>>>,
    server_mutex: &Arc<Mutex<Option<crate::server::ServerHandle>>>,
    cancelled_flag: &Arc<AtomicBool>,
    log_sink: &Arc<dyn Fn(&str, &str) + Send + Sync>,
    started_at_ms: u64,
    estimated_total_sec: u32,
    force_npm_ci: bool,
    replace_slot_id: Option<String>,
    replace_same_commit: bool,
    keep_only_latest: bool,
) -> Result<(InstalledVersion, Option<u32>, u32), AppError> {
    let app_dir_owned = app_data_dir.to_path_buf();
    let branch_owned = branch.to_string();
    let progress_app = app.clone();

    let (worktree_dir, sha, commit_msg, commit_date, pkg_version, needs_npm_ci, lock_sha) =
        tokio::task::spawn_blocking(move || {
            let progress: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |line| {
                emit_branch_step(&progress_app, 1, "git", started_at_ms, estimated_total_sec,
                    format!("1/4 Git: {line}"));
            });
            let repo_dir = ensure_internal_repo_fetched_with_progress(&app_dir_owned, Some(progress))?;
            let remote_ref = format!("refs/remotes/origin/{branch_owned}");
            let sha = run_git_checked(
                Some(&repo_dir),
                &["rev-parse", "--verify", "--end-of-options", &remote_ref],
                "Nepodařilo se najít cílový commit větve.",
            )?;
            let commit_msg = run_git_checked(
                Some(&repo_dir),
                &["log", "-1", "--format=%s", &sha, "--"],
                "Nepodařilo se přečíst zprávu commitu.",
            )?;
            let commit_date = run_git_checked(
                Some(&repo_dir),
                &["log", "-1", "--format=%cd", "--date=format:%Y-%m-%d %H:%M", &sha, "--"],
                "Nepodařilo se přečíst datum commitu.",
            )
            .ok()
            .filter(|s| !s.is_empty());

            let worktree_dir = prepare_worktree(&app_dir_owned, &repo_dir, &sha)?;

            let pkg_version = read_package_version_clean(&worktree_dir.join("package.json"));
            let lock_path = worktree_dir.join("package-lock.json");
            let lock_sha = if lock_path.is_file() {
                Some(compute_sha256_file(&lock_path)?)
            } else {
                None
            };

            let marker_path = worktree_dir.join(".launcher-lock.sha256");
            if force_npm_ci {
                let _ = fs::remove_file(&marker_path);
                let nm = worktree_dir.join("node_modules");
                if nm.exists() {
                    let _ = fs::remove_dir_all(&nm);
                }
            }
            let existing_marker = fs::read_to_string(&marker_path).ok();
            let node_modules_exists = worktree_dir.join("node_modules").is_dir();
            let needs_npm_ci = force_npm_ci
                || !node_modules_exists
                || match (&lock_sha, &existing_marker) {
                    (Some(cur), Some(prev)) => cur.trim() != prev.trim(),
                    _ => true,
                };

            Ok::<_, AppError>((
                worktree_dir,
                sha,
                commit_msg,
                commit_date,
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

    let npm_ci_sec = if needs_npm_ci {
        emit_branch_step(
            app,
            2,
            "deps",
            started_at_ms,
            estimated_total_sec,
            format!("2/4 Závislosti: instaluji balíčky (`npm ci`) pro {branch}…"),
        );
        let ci_start = Instant::now();
        run_cancellable_npm_step(
            &worktree_dir,
            &["ci"],
            active_build,
            cancelled_flag,
            log_sink,
            &format!("Spouštím `{} ci` v interní cache…", platform::NPM_DISPLAY_NAME),
        )
        .await?;

        if let Some(hash) = &lock_sha {
            let _ = fs::write(worktree_dir.join(".launcher-lock.sha256"), hash.as_bytes());
        }
        Some(ci_start.elapsed().as_secs().max(1) as u32)
    } else {
        log_sink(
            "info",
            "Závislosti `node_modules` odpovídají package-lock.json — přeskakuji `npm ci` (přechod na 3/4).",
        );
        None
    };

    emit_branch_step(
        app,
        3,
        "build",
        started_at_ms,
        estimated_total_sec,
        format!("3/4 Build: sestavuji {branch} (`npm run build`)…"),
    );
    let build_start = Instant::now();
    run_cancellable_npm_step(
        &worktree_dir,
        &["run", "build"],
        active_build,
        cancelled_flag,
        log_sink,
        &format!("Spouštím `{} run build` pro větev {branch}…", platform::NPM_DISPLAY_NAME),
    )
    .await?;
    let npm_build_sec = build_start.elapsed().as_secs().max(1) as u32;

    emit_branch_step(
        app,
        4,
        "install",
        started_at_ms,
        estimated_total_sec,
        format!("4/4 Ukládám verzi {branch} do knihovny…"),
    );

    let active_server_root = {
        let srv_guard = server_mutex.lock().await;
        srv_guard.as_ref().map(|s| s.root_dir.clone())
    };

    let versions_owned = versions_root.to_path_buf();
    let branch_owned = branch.to_string();
    let installed = tokio::task::spawn_blocking(move || {
        let dist_dir = worktree_dir.join("dist");
        let changelog_snapshot = read_bounded_changelog_snapshot(&worktree_dir);
        let version_label = resolve_branch_version_label(
            &branch_owned,
            pkg_version.as_deref(),
            changelog_snapshot.as_deref(),
        );

        if let Some(target_id) = replace_slot_id {
            return crate::versions::replace_version_dist_preserving_meta(
                &versions_owned,
                &target_id,
                &dist_dir,
                false,
                Some(version_label),
                Some(sha),
                if commit_msg.is_empty() {
                    None
                } else {
                    Some(commit_msg)
                },
                commit_date,
                changelog_snapshot,
                Some("manifest".to_string()),
            );
        }

        if replace_same_commit || keep_only_latest {
            if let Some(existing) = crate::versions::find_replaceable_branch_slot(
                &versions_owned,
                &branch_owned,
                &sha,
                keep_only_latest,
                active_server_root.as_deref(),
            ) {
                return crate::versions::replace_version_dist_preserving_meta(
                    &versions_owned,
                    &existing.id,
                    &dist_dir,
                    false,
                    Some(version_label),
                    Some(sha),
                    if commit_msg.is_empty() {
                        None
                    } else {
                        Some(commit_msg)
                    },
                    commit_date,
                    changelog_snapshot,
                    Some("manifest".to_string()),
                );
            }
        }

pub fn extract_semver_from_text(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    for i in 0..bytes.len() {
        if !bytes[i].is_ascii_digit() {
            continue;
        }
        if i > 0 && (bytes[i - 1].is_ascii_digit() || bytes[i - 1] == b'.') {
            continue;
        }
        let rest = &input[i..];
        let mut parts = rest.splitn(4, '.');
        let major = parts.next()?;
        let minor = parts.next()?;
        let patch_raw = parts.next()?;
        let patch: String = patch_raw.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !major.is_empty()
            && major.chars().all(|c| c.is_ascii_digit())
            && !minor.is_empty()
            && minor.chars().all(|c| c.is_ascii_digit())
            && !patch.is_empty()
        {
            return Some(format!("{major}.{minor}.{patch}"));
        }
    }
    None
}

pub fn resolve_branch_version_label(
    branch: &str,
    pkg_version: Option<&str>,
    changelog_snapshot: Option<&str>,
) -> String {
    let mut best: Option<(u64, u64, u64, String)> = None;
    let mut consider = |candidate: Option<String>| {
        if let Some(s) = candidate {
            if let Some(ver) = extract_semver_from_text(&s) {
                let nums: Vec<u64> = ver.split('.').filter_map(|p| p.parse::<u64>().ok()).collect();
                if nums.len() == 3 {
                    let (a, b, c) = (nums[0], nums[1], nums[2]);
                    if best.as_ref().map(|(ba, bb, bc, _)| (a, b, c) > (*ba, *bb, *bc)).unwrap_or(true) {
                        best = Some((a, b, c, ver));
                    }
                }
            }
        }
    };

    consider(pkg_version.map(|s| s.to_string()));
    consider(extract_semver_from_text(branch));
    if let Some(snap) = changelog_snapshot {
        if let Some(first_line) = snap.lines().find(|l| l.trim_start().starts_with('#')) {
            consider(Some(first_line.to_string()));
        }
    }

    best.map(|(_, _, _, v)| v)
        .or_else(|| pkg_version.map(|s| s.to_string()))
        .unwrap_or_else(|| branch.to_string())
}

        let short_sha: String = sha.chars().take(7).collect();
        let display_name = if branch_owned == "main" {
            format!("Main ({short_sha})")
        } else {
            format!("{} ({short_sha})", branch_owned)
        };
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
                commit_date,
                pinned: false,
                release_notes: None,
                changelog_snapshot,
                sha256: None,
                checksum_status: None,
            },
        )
    })
    .await
    .map_err(|err| AppError::io("Ukládání sestavené verze selhalo.", err))??;

    Ok((installed, npm_ci_sec, npm_build_sec))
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

        assert!(is_safe_tag_name("v0.20.0"));
        assert!(is_safe_tag_name("v0.21.0-rc.1"));
        assert!(!is_safe_tag_name("-flag"));
        assert!(!is_safe_tag_name("v1..2"));
        assert!(!is_safe_tag_name("v1/2"));
    }

    #[test]
    fn parses_ls_remote_heads_and_sorts_main_first() {
        let sample = "\
4b2d5c1f847b1973c4dba46644421be6752472a8\trefs/heads/dev/v0.21.0-survival-2
725ce57a38dc193bc3f33a613315306edf4fa2e4\trefs/heads/main
not-a-valid-sha\trefs/heads/dev/broken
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
    fn summarizes_ci_check_runs_with_startup_failure_stale_and_skipped() {
        let startup_fail = vec![
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("success".to_string()),
            },
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("startup_failure".to_string()),
            },
        ];
        let res = summarize_check_runs(&startup_fail).expect("summary");
        assert_eq!(res.state, "failure");
        assert!(res.summary.contains("1/2"));

        let stale_fail = vec![ApiCheckRun {
            status: "completed".to_string(),
            conclusion: Some("stale".to_string()),
        }];
        assert_eq!(
            summarize_check_runs(&stale_fail).expect("stale").state,
            "failure"
        );

        let with_skipped = vec![
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("success".to_string()),
            },
            ApiCheckRun {
                status: "completed".to_string(),
                conclusion: Some("skipped".to_string()),
            },
        ];
        let skipped_res = summarize_check_runs(&with_skipped).expect("skipped");
        assert_eq!(skipped_res.state, "success");
        assert_eq!(skipped_res.summary, "CI prošlo (1/1)");

        let all_skipped = vec![ApiCheckRun {
            status: "completed".to_string(),
            conclusion: Some("skipped".to_string()),
        }];
        let all_skipped_res = summarize_check_runs(&all_skipped).expect("all skipped");
        assert_eq!(all_skipped_res.state, "neutral");
        assert!(all_skipped_res.summary.contains("0/1"));
    }

    #[test]
    fn bounded_changelog_snapshot_trims_partial_utf8_at_boundary() {
        let dir = tempfile::tempdir().expect("tempdir");
        let chunk = "č".repeat(MAX_CHANGELOG_SNAPSHOT_BYTES / 2 + 100);
        fs::write(dir.path().join("CHANGELOG.md"), chunk.as_bytes()).expect("write");

        let snap = read_bounded_changelog_snapshot(dir.path()).expect("snapshot");
        assert!(!snap.contains('\u{FFFD}'));
        assert!(snap.len() <= MAX_CHANGELOG_SNAPSHOT_BYTES);
    }

    /// Runs a shell line the way Git runs its own helpers.
    fn git_shell(line: &str, limit: GitLimit) -> Result<String, AppError> {
        let alias = format!("alias.probe=!{line}");
        run_git_checked_with_progress(None, &["-c", &alias, "probe"], "Zkouška.", limit, None)
    }


    #[test]
    fn a_slow_transfer_goes_on_and_a_silent_one_ends() {
        let quiet = Duration::from_secs(2);
        let slow = git_shell("for i in 1 2 3 4 5 6 7; do echo . >&2; sleep 0.5; done; echo done", GitLimit::Stalled(quiet, None));
        assert_eq!(slow.expect("longer than the limit, never silent"), "done");

        let start = Instant::now();
        let silent = git_shell("sleep 30", GitLimit::Stalled(quiet, None)).expect_err("silent");
        assert_eq!(silent.code, "TIMEOUT");
        assert!(start.elapsed() < Duration::from_secs(15));
    }

    #[test]
    fn a_growing_pack_counts_as_progress() {
        let dir = tempfile::tempdir().expect("tempdir");
        let packs = dir.path().join("objects").join("pack");
        fs::create_dir_all(&packs).expect("mkdir");
        let mut pack = fs::File::create(packs.join("tmp_pack_1")).expect("pack");
        let writer = std::thread::spawn(move || {
            for _ in 0..12 {
                std::io::Write::write_all(&mut pack, &[0; 512]).expect("write");
                std::thread::sleep(Duration::from_millis(300));
            }
        });
        let silent = git_shell("sleep 3.4; echo done", GitLimit::Stalled(Duration::from_secs(2), Some(dir.path())));
        assert_eq!(silent.expect("the pack grew"), "done");
        writer.join().expect("writer");
    }

    #[test]
    fn real_git_repo_commands_rev_parse_log_and_second_checkout_work() {
        let dir = tempfile::tempdir().expect("tempdir");
        let origin_dir = dir.path().join("origin");
        fs::create_dir_all(&origin_dir).expect("mkdir");

        run_git_checked(Some(&origin_dir), &["init", "-b", "main"], "init").expect("init");
        run_git_checked(Some(&origin_dir), &["config", "user.email", "test@example.com"], "email").expect("email");
        run_git_checked(Some(&origin_dir), &["config", "user.name", "Test"], "name").expect("name");

        fs::write(origin_dir.join("file.txt"), "one").expect("write 1");
        run_git_checked(Some(&origin_dir), &["add", "--", "file.txt"], "add 1").expect("add 1");
        run_git_checked(Some(&origin_dir), &["commit", "-m", "feat: first commit"], "c1").expect("c1");
        let sha1 = run_git_checked(Some(&origin_dir), &["rev-parse", "--verify", "--end-of-options", "HEAD"], "sha1").expect("sha1");

        fs::write(origin_dir.join("file.txt"), "two").expect("write 2");
        run_git_checked(Some(&origin_dir), &["add", "--", "file.txt"], "add 2").expect("add 2");
        run_git_checked(Some(&origin_dir), &["commit", "-m", "fix: second commit"], "c2").expect("c2");
        let sha2 = run_git_checked(Some(&origin_dir), &["rev-parse", "--verify", "--end-of-options", "HEAD"], "sha2").expect("sha2");

        let mirror_dir = dir.path().join("mirror");
        let origin_url = origin_dir.to_string_lossy().to_string();
        let mirror_str = mirror_dir.to_string_lossy().to_string();
        run_git_checked(
            None,
            &["clone", "--no-checkout", "--", &origin_url, &mirror_str],
            "clone",
        )
        .expect("clone");

        let resolved = run_git_checked(
            Some(&mirror_dir),
            &["rev-parse", "--verify", "--end-of-options", "refs/remotes/origin/main"],
            "rev-parse remote ref",
        )
        .expect("rev-parse remote ref");
        assert_eq!(resolved, sha2);

        let range = format!("{sha1}..refs/remotes/origin/main");
        let log_range = run_git_checked(
            Some(&mirror_dir),
            &["log", "--oneline", "-n", "15", &range, "--"],
            "log range",
        )
        .expect("log range");
        let parsed = parse_git_log_oneline(&log_range, 15);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].message, "fix: second commit");

        let subj = run_git_checked(
            Some(&mirror_dir),
            &["log", "-1", "--format=%s", &sha2, "--"],
            "log subject",
        )
        .expect("log subject");
        assert_eq!(subj, "fix: second commit");

        let wt_dir = dir.path().join("build-worktree");
        let wt_str = wt_dir.to_string_lossy().to_string();
        run_git_checked(
            Some(&mirror_dir),
            &["worktree", "add", "--detach", "--", &wt_str, &sha1],
            "worktree add",
        )
        .expect("worktree add");
        assert_eq!(fs::read_to_string(wt_dir.join("file.txt")).expect("read 1"), "one");

        // Simulate 2nd build checkout on existing worktree.
        run_git_checked(
            Some(&wt_dir),
            &["checkout", "--detach", "--force", &sha2, "--"],
            "second checkout",
        )
        .expect("second checkout");
        assert_eq!(fs::read_to_string(wt_dir.join("file.txt")).expect("read 2"), "two");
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

    #[test]
    fn launcher_update_only_considers_releases_for_this_system() {
        let parse = || -> Vec<ApiLauncherRelease> {
            serde_json::from_str(
                r#"[
                {"tag_name":"v0.6.0","html_url":"mac","assets":[{"name":"Tideland.Launcher_0.6.0_universal.dmg","browser_download_url":"https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v1/Tideland.dmg"}]},
                {"tag_name":"v0.5.2","html_url":"win","assets":[{"name":"Tideland.Launcher_0.5.2_x64-setup.exe","browser_download_url":"https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v2/Tideland.exe"}]},
                {"tag_name":"v0.7.0","html_url":"draft","draft":true,"assets":[{"name":"a.exe"}]},
                {"tag_name":"v9.0.0","html_url":"empty"}]"#,
            )
            .expect("releases")
        };
        let tag = |suffixes: &[&str]| newest_installable_release(parse(), suffixes).map(|r| r.tag_name);
        assert_eq!(tag(&[".dmg"]).as_deref(), Some("v0.6.0"));
        assert_eq!(tag(&[".exe", ".msi"]).as_deref(), Some("v0.5.2"));
        assert_eq!(tag(&[".deb"]), None);
        // Installed 0.5.2 sees the shared 0.6.0 as an update, an installed 0.6.0 does not.
        assert!(is_newer_semver("v0.6.0", "0.5.2"));
        assert!(!is_newer_semver("v0.6.0", "0.6.0"));
        assert!(is_launcher_asset_eligible(
            "Tideland_0.6.0_x64-setup.exe",
            &[".exe"],
            true
        ));
        assert!(!is_launcher_asset_eligible(
            "Tideland_0.6.0_arm64-setup.exe",
            &[".exe"],
            true
        ));
        assert!(is_launcher_asset_eligible(
            "Tideland_0.6.0_universal.dmg",
            &[".dmg"],
            false
        ));
    }
}
