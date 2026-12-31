//! Finds copies of the game that the launcher does not manage: unpacked builds and downloaded archives.
//! It only reads names, the page of the game and the table of contents of an archive.
use crate::error::AppError;
use chrono::{DateTime, Local};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX_DEPTH: usize = 4;
const MAX_ENTRIES: usize = 60_000;
const MAX_ARCHIVES: usize = 200;
const MAX_RESULTS: usize = 40;
const MAX_INDEX_BYTES: u64 = 64 * 1024;
const TIME_LIMIT: Duration = Duration::from_secs(12);
const SKIPPED_DIRS: [&str; 6] = ["node_modules", "target", "$recycle.bin", "library", "appdata", "__macosx"];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FoundGame {
    /// `external-dist` can be played where it is, `archive-zip` has to be imported.
    pub kind: &'static str,
    pub path: String,
    pub name: String,
    pub size_bytes: Option<u64>,
    pub modified_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderReport {
    pub games: Vec<FoundGame>,
    pub searched: Vec<String>,
    /// The search ended at a limit, so there may be more.
    pub incomplete: bool,
}

/// The page of a built game loads its code from `assets/`. The source code and the website of the game do not.
fn is_game_page(html: &str) -> bool {
    let lower = html.to_lowercase();
    let title = lower
        .split_once("<title>")
        .and_then(|(_, rest)| rest.split_once("</title>"))
        .map(|(title, _)| title);
    title.is_some_and(|t| t.trim_start().starts_with("tideland") && !t.contains("launcher"))
        && lower.split("<script").skip(1).any(|rest| {
            let tag = rest.split('>').next().unwrap_or_default();
            ["src=\"./assets/", "src=\"/assets/", "src=\"assets/"].iter().any(|src| tag.contains(src))
        })
}

fn read_page(reader: impl Read) -> Option<String> {
    let mut bytes = Vec::new();
    reader.take(MAX_INDEX_BYTES).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn is_game_folder(dir: &Path) -> bool {
    dir.is_absolute()
        && dir.join("assets").is_dir()
        && fs::File::open(dir.join("index.html"))
            .ok()
            .and_then(read_page)
            .is_some_and(|html| is_game_page(&html))
}

fn is_game_archive(path: &Path) -> bool {
    let Some(mut zip) = fs::File::open(path).ok().and_then(|f| zip::ZipArchive::new(f).ok()) else {
        return false;
    };
    // The same places as `detect_extracted_dist_root`: root, dist/, wrapper/ and wrapper/dist/.
    let Some(page) = zip
        .file_names()
        .filter(|name| {
            let parts: Vec<&str> = name.split('/').collect();
            parts.last() == Some(&"index.html") && (parts.len() <= 2 || (parts.len() == 3 && parts[1] == "dist"))
        })
        .min_by_key(|name| name.len())
        .map(ToString::to_string)
    else {
        return false;
    };
    let html = zip.by_name(&page).ok().and_then(read_page);
    html.is_some_and(|html| is_game_page(&html))
}

/// Reading a file that lies only in the cloud would download it.
fn is_only_in_cloud(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const OFFLINE: u32 = 0x1000;
        const RECALL_ON_OPEN: u32 = 0x4_0000;
        const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
        meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

fn modified_label(meta: &fs::Metadata) -> Option<String> {
    let time: DateTime<Local> = meta.modified().ok()?.into();
    Some(time.format("%Y-%m-%d %H:%M").to_string())
}

/// `dist` says nothing, so the name of the folder above goes with it.
fn folder_name(dir: &Path) -> String {
    let own = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match dir.parent().and_then(Path::file_name) {
        Some(parent) if own.eq_ignore_ascii_case("dist") => format!("{} / {own}", parent.to_string_lossy()),
        _ => own,
    }
}

pub fn find_games(roots: &[PathBuf], excluded: &[PathBuf]) -> FinderReport {
    let started = Instant::now();
    let excluded: Vec<PathBuf> = excluded.iter().filter_map(|p| fs::canonicalize(p).ok()).collect();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut games = Vec::new();
    let mut searched = Vec::new();
    let mut entries_left = MAX_ENTRIES;
    let mut archives_left = MAX_ARCHIVES;
    let mut incomplete = false;
    let mut queue: std::collections::VecDeque<(PathBuf, usize)> = std::collections::VecDeque::new();
    for root in roots.iter().filter(|r| r.is_absolute() && r.is_dir()) {
        searched.push(root.display().to_string());
        queue.push_back((root.clone(), 0));
    }

    'search: while let Some((dir, depth)) = queue.pop_front() {
        let Ok(canonical) = fs::canonicalize(&dir) else { continue };
        if excluded.iter().any(|e| canonical.starts_with(e)) || !seen.insert(canonical) {
            continue;
        }
        if is_game_folder(&dir) {
            games.push(FoundGame {
                kind: "external-dist",
                name: folder_name(&dir),
                size_bytes: None,
                modified_at: fs::metadata(dir.join("index.html")).ok().as_ref().and_then(modified_label),
                path: dir.display().to_string(),
            });
            if games.len() >= MAX_RESULTS {
                incomplete = true;
                break;
            }
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            if entries_left == 0 || started.elapsed() > TIME_LIMIT {
                incomplete = true;
                break 'search;
            }
            entries_left -= 1;
            let Ok(kind) = entry.file_type() else { continue };
            let name = entry.file_name().to_string_lossy().to_lowercase();
            // Links are not followed, so the search stays inside the folders it was given.
            if kind.is_symlink() || name.starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                if depth < MAX_DEPTH && !SKIPPED_DIRS.contains(&name.as_str()) {
                    queue.push_back((entry.path(), depth + 1));
                }
                continue;
            }
            if !name.ends_with(".zip") {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if is_only_in_cloud(&meta) {
                continue;
            }
            if archives_left == 0 {
                incomplete = true;
                continue;
            }
            archives_left -= 1;
            let path = entry.path();
            if is_game_archive(&path) {
                games.push(FoundGame {
                    kind: "archive-zip",
                    name: entry.file_name().to_string_lossy().into_owned(),
                    size_bytes: Some(meta.len()),
                    modified_at: modified_label(&meta),
                    path: path.display().to_string(),
                });
                if games.len() >= MAX_RESULTS {
                    incomplete = true;
                    break 'search;
                }
            }
        }
    }
    games.sort_by(|a, b| b.modified_at.cmp(&a.modified_at));
    FinderReport { games, searched, incomplete }
}

/// Paths come from the window, so each one is checked again before anything is done with it.
pub fn checked_game_path(raw: &str) -> Result<PathBuf, AppError> {
    let path = PathBuf::from(raw.trim());
    if path.is_absolute() && (is_game_folder(&path) || (path.is_file() && is_game_archive(&path))) {
        return Ok(path);
    }
    Err(AppError::not_found(
        "Hra už na tomto místě není, nebo to není sestavený Tideland.",
        path.display().to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    const PAGE: &str = "<html><title>TIDELAND — Survive the quiet</title><script src=\"./assets/a.js\"></script></html>";

    fn game(dir: &Path) {
        fs::create_dir_all(dir.join("assets")).expect("assets");
        fs::write(dir.join("index.html"), PAGE).expect("page");
    }

    fn archive(path: &Path, page_path: &str, page: &str) {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).expect("zip"));
        zip.start_file(page_path, zip::write::SimpleFileOptions::default()).expect("entry");
        zip.write_all(page.as_bytes()).expect("write");
        zip.finish().expect("finish");
    }

    #[test]
    fn finds_builds_and_archives_and_leaves_the_rest() {
        let root = tempdir().expect("tempdir");
        let at = |p: &str| root.path().join(p);
        game(&at("Tideland-v0.21/dist"));
        game(&at("node_modules/tideland"));
        game(&at("managed/versions/one"));
        game(&at("a/b/c/d/e/too-deep"));
        // The page of the source code cannot be played.
        fs::create_dir_all(at("source/assets")).expect("source");
        fs::write(at("source/index.html"), PAGE.replace("./assets/a.js", "./src/main.ts")).expect("page");
        // The website of the game has the same title.
        fs::create_dir_all(at("website/assets")).expect("website");
        fs::write(at("website/index.html"), PAGE.replace("./assets/a.js", "js/main.js") + "<img src=\"assets/a.webp\">").expect("page");
        fs::create_dir_all(at("other/assets")).expect("other");
        fs::write(at("other/index.html"), "<title>Another game</title>").expect("page");
        archive(&at("dist.zip"), "index.html", PAGE);
        archive(&at("wrapped.zip"), "Tideland/dist/index.html", PAGE);
        archive(&at("deep.zip"), "a/b/c/index.html", PAGE);
        archive(&at("foreign.zip"), "index.html", "<title>Another game</title>");
        fs::write(at("broken.zip"), b"PK no archive").expect("broken");

        let report = find_games(&[root.path().to_path_buf(), root.path().to_path_buf()], &[at("managed")]);
        let mut names: Vec<_> = report.games.iter().map(|g| (g.kind, g.name.as_str())).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [("archive-zip", "dist.zip"), ("archive-zip", "wrapped.zip"), ("external-dist", "Tideland-v0.21 / dist")]
        );
        assert!(!report.incomplete);
    }

    #[test]
    fn a_path_is_checked_again_before_use() {
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("game");
        game(&dir);
        assert!(checked_game_path(&dir.display().to_string()).is_ok());
        assert!(checked_game_path("game").is_err());
        assert!(checked_game_path(&root.path().display().to_string()).is_err());
        fs::remove_file(dir.join("index.html")).expect("remove");
        assert!(checked_game_path(&dir.display().to_string()).is_err());
    }
}
