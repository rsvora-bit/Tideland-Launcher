use crate::error::AppError;
use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, Request, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::Router;
use chrono::Local;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_util::io::ReaderStream;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub running: bool,
    pub port: Option<u16>,
    pub url: Option<String>,
    pub source_id: Option<String>,
    pub source_label: Option<String>,
    pub root_dir: Option<String>,
    pub started_at: Option<String>,
    #[serde(default)]
    pub browser_running: bool,
}

pub struct ServerHandle {
    pub port: u16,
    pub source_id: String,
    pub source_label: String,
    pub root_dir: PathBuf,
    pub started_at: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn status(&self) -> ServerStatus {
        ServerStatus {
            running: true,
            port: Some(self.port),
            url: Some(format!("http://127.0.0.1:{}/", self.port)),
            source_id: Some(self.source_id.clone()),
            source_label: Some(self.source_label.clone()),
            root_dir: Some(self.root_dir.to_string_lossy().to_string()),
            started_at: Some(self.started_at.clone()),
            browser_running: false,
        }
    }

    pub async fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.join_handle.take() {
            let mut handle = handle;
            if tokio::time::timeout(std::time::Duration::from_millis(500), &mut handle)
                .await
                .is_err()
            {
                handle.abort();
                let _ = handle.await;
            }
        }
    }
}

const PORT_BIND_ATTEMPTS: u32 = 5;
const PORT_BIND_PAUSE: std::time::Duration = std::time::Duration::from_millis(20);
const PORT_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Clone)]
struct ServerState {
    canonical_root: Arc<PathBuf>,
    port: u16,
    source_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathValidation {
    File(PathBuf),
    SpaFallback,
    NotFound,
    Forbidden,
    BadRequest,
}

/// Binds the game port. SO_REUSEADDR lets a loopback bind succeed on macOS even when another
/// program listens on 0.0.0.0, so a port that answers is treated as occupied first.
async fn try_bind_local_listener(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let probe = tokio::time::timeout(PORT_PROBE_TIMEOUT, tokio::net::TcpStream::connect(addr)).await;
    if matches!(probe, Ok(Ok(_))) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "another program is listening on this port",
        ));
    }
    let listener = crate::platform::bind_listener_guarded(addr)?;
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

/// A process that is just starting can hold a copy of the previous listener for a moment, until
/// the system closes it during exec. The short wait covers only that; another program keeps the
/// port longer and is still reported as PORT_IN_USE.
async fn bind_local_listener(addr: SocketAddr) -> std::io::Result<TcpListener> {
    for _ in 1..PORT_BIND_ATTEMPTS {
        match try_bind_local_listener(addr).await {
            Err(err) if err.kind() == std::io::ErrorKind::AddrInUse => {
                tokio::time::sleep(PORT_BIND_PAUSE).await;
            }
            result => return result,
        }
    }
    try_bind_local_listener(addr).await
}

pub async fn start_server(
    root_dir: PathBuf,
    port: u16,
    source_id: String,
    source_label: String,
) -> Result<ServerHandle, AppError> {
    if port < 1024 {
        return Err(AppError::invalid_input(
            "Port serveru musí být alespoň 1024.",
            format!("port={port}"),
        ));
    }

    if !root_dir.is_dir() {
        return Err(AppError::not_found(
            "Složka s buildem hry neexistuje.",
            root_dir.display().to_string(),
        ));
    }

    let canonical_root = tokio::fs::canonicalize(&root_dir).await.map_err(|err| {
        AppError::io("Nepodařilo se zkanonikalizovat složku buildu.", err)
    })?;

    let index_file = canonical_root.join("index.html");
    if !index_file.is_file() {
        return Err(AppError::not_found(
            "Ve vybraném buildu chybí index.html. Nejprve projekt sestavte nebo vyberte platnou verzi.",
            index_file.display().to_string(),
        ));
    }

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = bind_local_listener(addr).await.map_err(|err| {
        if err.kind() == std::io::ErrorKind::AddrInUse {
            AppError::new(
                "PORT_IN_USE",
                format!(
                    "Port {port} je obsazen jiným programem. Zavřete aplikaci na tomto portu nebo nastavte jiný port."
                ),
                err.to_string(),
            )
        } else {
            AppError::io(
                format!("Nepodařilo se spustit lokální server na 127.0.0.1:{port}."),
                err,
            )
        }
    })?;

    let router = build_router(canonical_root.clone(), port, source_id.clone());
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

    let join_handle = tokio::spawn(async move {
        let server = axum::serve(listener, router).with_graceful_shutdown(async move {
            let _ = shutdown_rx.await;
        });
        let _ = server.await;
    });

    Ok(ServerHandle {
        port,
        source_id,
        source_label,
        root_dir: canonical_root,
        started_at: Local::now().format("%H:%M:%S").to_string(),
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

pub const BROWSER_CHECK_PATH: &str = "/__launcher/check";

pub fn build_router(canonical_root: PathBuf, port: u16, source_id: String) -> Router {
    let state = ServerState {
        canonical_root: Arc::new(canonical_root),
        port,
        source_id,
    };
    Router::new().fallback(serve_asset).with_state(state)
}

fn is_allowed_local_host(host_header: Option<&HeaderValue>, expected_port: u16) -> bool {
    let Some(raw) = host_header.and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let expected_ip = format!("127.0.0.1:{expected_port}");
    let expected_localhost = format!("localhost:{expected_port}");
    let trimmed = raw.trim();
    trimmed == expected_ip || trimmed.eq_ignore_ascii_case(&expected_localhost)
}

async fn serve_asset(State(state): State<ServerState>, req: Request<Body>) -> Response {
    if !is_allowed_local_host(req.headers().get(header::HOST), state.port) {
        return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
    }

    let method = req.method().clone();
    if method != Method::GET && method != Method::HEAD {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            "Metoda není podporována.",
        )
            .into_response();
    }

    let raw_path = req.uri().path();
    // Same address as the game, so it sees the same graphics and the same store of saves.
    if raw_path == BROWSER_CHECK_PATH {
        return ([(header::CACHE_CONTROL, "no-store")], Html(include_str!("check.html"))).into_response();
    }
    let resolution = resolve_safe_request(&state.canonical_root, raw_path).await;

    let file_path = match resolution {
        PathValidation::File(p) => p,
        PathValidation::SpaFallback => state.canonical_root.join("index.html"),
        PathValidation::NotFound => {
            return (StatusCode::NOT_FOUND, "404 Not Found").into_response();
        }
        PathValidation::Forbidden => {
            return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
        }
        PathValidation::BadRequest => {
            return (StatusCode::BAD_REQUEST, "400 Bad Request").into_response();
        }
    };

    let canonical_target = match tokio::fs::canonicalize(&file_path).await {
        Ok(p) => p,
        Err(_) => return (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
    };
    if !canonical_target.starts_with(state.canonical_root.as_ref()) {
        return (StatusCode::FORBIDDEN, "403 Forbidden").into_response();
    }

    let file = match tokio::fs::File::open(&canonical_target).await {
        Ok(f) => f,
        Err(_) => return (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
    };

    let meta = file.metadata().await.ok();
    let size = meta.as_ref().map(|m| m.len());
    let mime = mime_for_path(&canonical_target);
    let is_html = canonical_target
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
        .unwrap_or(false);

    let etag = if !is_html {
        meta.as_ref().and_then(|m| compute_etag(m, &state.source_id))
    } else {
        None
    };

    if let Some(tag) = &etag {
        let if_none_match = req
            .headers()
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok());
        if let Some(header_val) = if_none_match {
            if etag_matches(header_val, tag) {
                let mut not_mod = Response::builder()
                    .status(StatusCode::NOT_MODIFIED)
                    .header(
                        header::CACHE_CONTROL,
                        HeaderValue::from_static("no-cache"),
                    )
                    .header(
                        header::X_CONTENT_TYPE_OPTIONS,
                        HeaderValue::from_static("nosniff"),
                    );
                if let Ok(etag_val) = HeaderValue::from_str(tag) {
                    not_mod = not_mod.header(header::ETAG, etag_val);
                }
                return not_mod
                    .body(Body::empty())
                    .unwrap_or_else(|_| StatusCode::NOT_MODIFIED.into_response());
            }
        }
    }

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, HeaderValue::from_static(mime))
        .header(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );

    if is_html {
        builder = builder.header(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache, no-store, must-revalidate"),
        );
    } else {
        builder = builder.header(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        if let Some(tag) = &etag {
            if let Ok(etag_val) = HeaderValue::from_str(tag) {
                builder = builder.header(header::ETAG, etag_val);
            }
        }
    }

    if let Some(len) = size {
        builder = builder.header(header::CONTENT_LENGTH, len);
    }

    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        let stream = ReaderStream::new(file);
        Body::from_stream(stream)
    };

    builder
        .body(body)
        .unwrap_or_else(|_| (StatusCode::INTERNAL_SERVER_ERROR, "500 Error").into_response())
}

pub async fn resolve_safe_request(canonical_root: &Path, raw_uri_path: &str) -> PathValidation {
    let lower_raw = raw_uri_path.to_ascii_lowercase();
    if raw_uri_path.contains('\\')
        || raw_uri_path.contains('\0')
        || lower_raw.contains("%5c")
        || lower_raw.contains("%00")
    {
        return PathValidation::Forbidden;
    }

    let decoded = match percent_decode_str(raw_uri_path).decode_utf8() {
        Ok(s) => s,
        Err(_) => return PathValidation::BadRequest,
    };

    if decoded.contains('\\') || decoded.contains('\0') {
        return PathValidation::Forbidden;
    }

    let trimmed = decoded.trim_start_matches('/');
    let mut segments: Vec<&str> = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() {
            continue;
        }
        if seg == ".." || seg == "." || seg.contains(':') {
            return PathValidation::Forbidden;
        }
        segments.push(seg);
    }

    if segments.is_empty() {
        let root_index = canonical_root.join("index.html");
        return match tokio::fs::canonicalize(&root_index).await {
            Ok(p) if p.starts_with(canonical_root) && p.is_file() => PathValidation::File(p),
            _ => PathValidation::NotFound,
        };
    }

    let mut candidate = canonical_root.to_path_buf();
    for seg in &segments {
        candidate.push(seg);
    }

    if let Ok(meta) = tokio::fs::metadata(&candidate).await {
        if let Ok(canonical_target) = tokio::fs::canonicalize(&candidate).await {
            if !canonical_target.starts_with(canonical_root) {
                return PathValidation::Forbidden;
            }
            if meta.is_file() {
                return PathValidation::File(canonical_target);
            }
            if meta.is_dir() {
                let dir_index = canonical_target.join("index.html");
                if let Ok(canonical_idx) = tokio::fs::canonicalize(&dir_index).await {
                    if canonical_idx.starts_with(canonical_root) && canonical_idx.is_file() {
                        return PathValidation::File(canonical_idx);
                    }
                }
            }
        }
    }

    let last_segment = segments.last().copied().unwrap_or("");
    if has_file_extension(last_segment) {
        PathValidation::NotFound
    } else {
        PathValidation::SpaFallback
    }
}

fn has_file_extension(segment: &str) -> bool {
    segment.contains('.')
}

fn fnv1a_64(input: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in input {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn compute_etag(meta: &std::fs::Metadata, source_id: &str) -> Option<String> {
    let len = meta.len();
    let nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let source_hash = fnv1a_64(source_id.as_bytes());
    Some(format!("\"{len:x}-{nanos:x}-{source_hash:x}\""))
}

fn etag_matches(header_val: &str, expected: &str) -> bool {
    let trimmed = header_val.trim();
    if trimmed == "*" {
        return true;
    }
    trimmed.split(',').any(|part| {
        let candidate = part.trim();
        let stripped = candidate.strip_prefix("W/").unwrap_or(candidate).trim();
        stripped == expected
    })
}

pub fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());

    match ext.as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("glb") => "model/gltf-binary",
        Some("gltf") => "model/gltf+json",
        Some("ktx2") => "image/ktx2",
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ogg") => "audio/ogg",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;
    use tokio::net::TcpListener;

    /// Ports below the ephemeral ranges of Linux (32768+) and macOS (49152+), so that the
    /// system never hands them to a parallel test between a release and the next bind.
    fn find_free_port() -> u16 {
        use std::sync::atomic::{AtomicU16, Ordering};
        static NEXT: AtomicU16 = AtomicU16::new(0);
        let base = 21_000 + (std::process::id() % 100) as u16 * 100;
        (0..100)
            .map(|_| base + NEXT.fetch_add(1, Ordering::Relaxed) % 100)
            .find(|port| {
                crate::platform::bind_listener_guarded(SocketAddr::from(([127, 0, 0, 1], *port)))
                    .is_ok()
            })
            .expect("free port")
    }

    #[test]
    fn mime_table_matches_required_types() {
        assert_eq!(mime_for_path(Path::new("index.html")), "text/html; charset=utf-8");
        assert_eq!(
            mime_for_path(Path::new("main.mjs")),
            "application/javascript; charset=utf-8"
        );
        assert_eq!(mime_for_path(Path::new("app.js")), "application/javascript; charset=utf-8");
        assert_eq!(mime_for_path(Path::new("rapier.wasm")), "application/wasm");
        assert_eq!(mime_for_path(Path::new("tree.glb")), "model/gltf-binary");
        assert_eq!(mime_for_path(Path::new("coast.webp")), "image/webp");
        assert_eq!(
            mime_for_path(Path::new("manifest.json")),
            "application/json; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn browser_check_page_is_served_only_to_local_hosts() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("index.html"), "<html>game</html>").expect("write");
        let port = find_free_port();
        let handle = start_server(dir.path().to_path_buf(), port, "test".into(), "Test".into()).await.expect("start");
        let url = format!("http://127.0.0.1:{port}{BROWSER_CHECK_PATH}");
        let client = reqwest::Client::new();
        let page = client.get(&url).send().await.expect("get").text().await.expect("text");
        assert!(page.contains("webgl2"));
        let foreign = client.get(&url).header("Host", "evil.example").send().await.expect("get");
        assert_eq!(foreign.status().as_u16(), 403);
        handle.stop().await;
    }

    #[tokio::test]
    async fn blocks_path_traversal_and_backslashes() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(&dist).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>ok</html>").expect("write");
        fs::write(dir.path().join("secret.txt"), "secret").expect("write");

        let canonical_root = fs::canonicalize(&dist).expect("canon");

        assert_eq!(
            resolve_safe_request(&canonical_root, "/../secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/%2e%2e/secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets/%2e%2e%2f%2e%2e/secret.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets\\evil.txt").await,
            PathValidation::Forbidden
        );
        assert_eq!(
            resolve_safe_request(&canonical_root, "/assets%5cevil.txt").await,
            PathValidation::Forbidden
        );
    }

    #[tokio::test]
    async fn returns_404_for_missing_extension_and_spa_fallback_for_routes() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(dist.join("assets")).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>spa</html>").expect("write");
        fs::write(dist.join("assets").join("tree.glb"), b"glTF").expect("write");

        let port = find_free_port();
        let handle = start_server(
            dist.clone(),
            port,
            "test".to_string(),
            "Test Build".to_string(),
        )
        .await
        .expect("start_server");

        let client = reqwest::Client::new();
        let base = format!("http://127.0.0.1:{port}");

        let glb_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .send()
            .await
            .expect("glb");
        assert_eq!(glb_resp.status(), 200);
        assert_eq!(
            glb_resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("model/gltf-binary")
        );
        assert_eq!(
            glb_resp
                .headers()
                .get(reqwest::header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-cache")
        );
        let glb_etag = glb_resp
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .expect("ETag header on non-HTML asset")
            .to_string();

        let not_modified_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .header(reqwest::header::IF_NONE_MATCH, &glb_etag)
            .send()
            .await
            .expect("304 check");
        assert_eq!(not_modified_resp.status(), 304);
        assert!(not_modified_resp.bytes().await.expect("bytes").is_empty());

        let stale_etag_resp = client
            .get(format!("{base}/assets/tree.glb"))
            .header(reqwest::header::IF_NONE_MATCH, "\"stale-version-etag\"")
            .send()
            .await
            .expect("stale etag");
        assert_eq!(stale_etag_resp.status(), 200);

        let missing_resp = client
            .get(format!("{base}/assets/missing.glb"))
            .send()
            .await
            .expect("missing");
        assert_eq!(missing_resp.status(), 404);

        // Use a raw TCP HTTP request so client URL normalization does not strip `/%2e%2e/`.
        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("raw connect");
            stream
                .write_all(
                    format!("GET /%2e%2e/secret.txt HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .expect("raw write");
            let mut raw_resp = String::new();
            stream.read_to_string(&mut raw_resp).await.expect("raw read");
            assert!(
                raw_resp.starts_with("HTTP/1.1 403"),
                "Expected 403 Forbidden for raw traversal, got: {raw_resp}"
            );
        }

        // Parallel asset fetching check (concurrent requests on tokio runtime)
        let mut set = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let c = client.clone();
            let u = format!("{base}/assets/tree.glb");
            set.spawn(async move { c.get(u).send().await.expect("parallel get").status() });
        }
        while let Some(res) = set.join_next().await {
            assert_eq!(res.expect("join"), 200);
        }

        let spa_resp = client
            .get(format!("{base}/world/12"))
            .send()
            .await
            .expect("spa");
        assert_eq!(spa_resp.status(), 200);
        assert_eq!(
            spa_resp
                .headers()
                .get(reqwest::header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-cache, no-store, must-revalidate")
        );
        assert_eq!(spa_resp.text().await.expect("text"), "<html>spa</html>");

        handle.stop().await;

        // Binds like a real restart, which tolerates at most 80 ms.
        let rebound = bind_local_listener(SocketAddr::from(([127, 0, 0, 1], port))).await;
        assert!(rebound.is_ok(), "Port must be released after server stop: {rebound:?}");
    }

    #[tokio::test]
    async fn enforces_host_header_and_mixes_source_id_into_etag() {
        let dir = tempdir().expect("tempdir");
        let dist = dir.path().join("dist");
        fs::create_dir_all(dist.join("assets")).expect("mkdir");
        fs::write(dist.join("index.html"), "<html>v</html>").expect("write");
        let asset = dist.join("assets").join("ship.glb");
        fs::write(&asset, b"glb-bytes").expect("write asset");
        let meta = fs::metadata(&asset).expect("meta");

        let etag_a = compute_etag(&meta, "version:main-1").expect("etag a");
        let etag_b = compute_etag(&meta, "version:dev-2").expect("etag b");
        assert_ne!(etag_a, etag_b);

        let port = find_free_port();
        let handle = start_server(
            dist,
            port,
            "version:main-1".to_string(),
            "Main".to_string(),
        )
        .await
        .expect("start_server");

        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("connect");
            stream
                .write_all(
                    b"GET /assets/ship.glb HTTP/1.1\r\nHost: evil.example:4173\r\nConnection: close\r\n\r\n",
                )
                .await
                .expect("write");
            let mut raw = String::new();
            stream.read_to_string(&mut raw).await.expect("read");
            assert!(
                raw.starts_with("HTTP/1.1 403"),
                "Expected 403 Forbidden for non-localhost Host header, got: {raw}"
            );

            let mut local_stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("connect localhost");
            local_stream
                .write_all(
                    format!("GET /assets/ship.glb HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .expect("write localhost");
            let mut ok_raw = String::new();
            local_stream.read_to_string(&mut ok_raw).await.expect("read localhost");
            assert!(
                ok_raw.starts_with("HTTP/1.1 200"),
                "Expected 200 OK for localhost:<port>, got: {ok_raw}"
            );
        }

        handle.stop().await;
    }

    #[tokio::test]
    async fn occupied_port_reports_port_in_use() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("index.html"), "ok").expect("write");
        let blocker = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = blocker.local_addr().expect("addr").port();
        let res = start_server(dir.path().to_path_buf(), port, "dev".into(), "Dev".into()).await;
        assert_eq!(res.err().map(|e| e.code).as_deref(), Some("PORT_IN_USE"));
    }

    #[tokio::test]
    async fn program_on_all_interfaces_reports_port_in_use() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("index.html"), "ok").expect("write");
        let blocker = TcpListener::bind("0.0.0.0:0").await.expect("bind");
        let port = blocker.local_addr().expect("addr").port();
        let res = start_server(dir.path().to_path_buf(), port, "dev".into(), "Dev".into()).await;
        assert_eq!(res.err().map(|e| e.code).as_deref(), Some("PORT_IN_USE"));
    }

    #[cfg(unix)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Restart {
        /// No protection, as before v0.6.0.
        Plain,
        /// Spawning and binding exclude each other.
        Lock,
        /// What the launcher does.
        Launcher,
    }

    /// Restarts a listener while other threads spawn processes. Returns (restarts, busy ports).
    #[cfg(unix)]
    fn restart_listener_while_spawning(mode: Restart, port: u16) -> (u32, u32) {
        use std::process::{Command, Stdio};
        use std::sync::atomic::{AtomicBool, Ordering};
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let bind = || match mode {
            Restart::Plain => std::net::TcpListener::bind(addr).is_ok(),
            Restart::Lock => crate::platform::bind_listener_guarded(addr).is_ok(),
            Restart::Launcher => runtime.block_on(async { bind_local_listener(addr).await.is_ok() }),
        };
        let stop = AtomicBool::new(false);
        let stop = &stop;
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        let mut cmd = Command::new("/bin/sleep");
                        cmd.arg("0.2").stdin(Stdio::null());
                        let mut children: Vec<_> = (0..8)
                            .filter_map(|_| match mode {
                                Restart::Plain => cmd.spawn().ok(),
                                _ => crate::platform::spawn_guarded(&mut cmd).ok(),
                            })
                            .collect();
                        for child in &mut children {
                            let _ = child.wait();
                        }
                    }
                });
            }
            let (mut restarts, mut busy) = (0, 0);
            let started = std::time::Instant::now();
            while started.elapsed() < std::time::Duration::from_secs(4) {
                restarts += 1;
                if !bind() {
                    busy += 1;
                }
            }
            stop.store(true, Ordering::Relaxed);
            (restarts, busy)
        })
    }

    #[cfg(unix)]
    #[test]
    fn spawned_processes_never_keep_the_port() {
        let (restarts, busy) =
            restart_listener_while_spawning(Restart::Launcher, find_free_port());
        assert!(restarts > 100, "only {restarts} restarts");
        assert_eq!(busy, 0, "{busy} of {restarts} restarts found the port busy");
    }

    /// Evidence, not a gate: shows what each protection contributes.
    #[cfg(unix)]
    #[test]
    #[ignore = "run with --ignored --nocapture"]
    fn measure_port_leaks_with_and_without_the_lock() {
        for mode in [Restart::Plain, Restart::Lock, Restart::Launcher] {
            let (restarts, busy) = restart_listener_while_spawning(mode, find_free_port());
            println!("PORT-LEAK {mode:?} restarts={restarts} busy={busy}");
        }
    }
}
