//! A small built-in HTTP file server for static sites. It replaces `npx live-server`, so
//! static projects need no Node.js at all.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

fn registry() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Serve `root` on `127.0.0.1:port` until [`stop`] is called for `key`.
pub fn start(key: &str, root: PathBuf, port: u16) -> Result<(), String> {
    stop(key);
    let listener = TcpListener::bind(("0.0.0.0", port))
        .map_err(|e| format!("Cannot listen on port {port}: {e}"))?;
    let stop_flag = Arc::new(AtomicBool::new(false));
    registry()
        .lock()
        .map_err(|_| "static server registry poisoned".to_string())?
        .insert(key.to_string(), stop_flag.clone());

    thread::spawn(move || {
        for stream in listener.incoming() {
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }
            if let Ok(stream) = stream {
                let root = root.clone();
                thread::spawn(move || {
                    let _ = handle(stream, &root);
                });
            }
        }
    });
    Ok(())
}

/// Stop the server for `key`. Returns whether one was running.
pub fn stop(key: &str) -> bool {
    let flag = registry().lock().ok().and_then(|mut r| r.remove(key));
    match flag {
        Some(flag) => {
            flag.store(true, Ordering::SeqCst);
            true
        }
        None => false,
    }
}

/// Stop the server for `key` and unblock its accept loop by connecting once to `port`.
pub fn stop_and_wake(key: &str, port: u16) {
    if stop(key) {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let _ = TcpStream::connect_timeout(&addr, Duration::from_millis(300));
    }
}

pub fn is_serving(key: &str) -> bool {
    registry().lock().map(|r| r.contains_key(key)).unwrap_or(false)
}

fn handle(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    // Drain the headers.
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" || line == "\n" {
            break;
        }
    }
    let mut parts = request_line.split_whitespace();
    let (method, target) = match (parts.next(), parts.next()) {
        (Some(m), Some(t)) => (m, t),
        _ => return respond(&mut stream, 400, "text/plain; charset=utf-8", b"Bad request", false),
    };
    if method != "GET" && method != "HEAD" {
        return respond(&mut stream, 405, "text/plain; charset=utf-8", b"Method not allowed", false);
    }
    let head_only = method == "HEAD";
    let path_part = target.split(['?', '#']).next().unwrap_or("/");
    match resolve(root, path_part) {
        Some(file) => match fs::read(&file) {
            Ok(bytes) => respond(&mut stream, 200, content_type(&file), &bytes, head_only),
            Err(_) => respond(&mut stream, 404, "text/plain; charset=utf-8", b"Not found", head_only),
        },
        None => respond(&mut stream, 404, "text/plain; charset=utf-8", b"Not found", head_only),
    }
}

/// Map a request path to a file inside `root`, refusing anything that escapes it.
pub(crate) fn resolve(root: &Path, request_path: &str) -> Option<PathBuf> {
    let decoded = percent_decode(request_path);
    let mut path = root.to_path_buf();
    for component in Path::new(decoded.trim_start_matches('/')).components() {
        match component {
            Component::Normal(part) => path.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if path.is_dir() {
        path.push("index.html");
    }
    path.is_file().then_some(path)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn respond(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()?;
    let _ = stream.shutdown(Shutdown::Both);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn temp_site(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hive-static-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("css")).unwrap();
        fs::write(dir.join("index.html"), "<h1>hi</h1>").unwrap();
        fs::write(dir.join("css/app.css"), "body{}").unwrap();
        dir
    }

    #[test]
    fn resolves_files_and_index() {
        let root = temp_site("resolve");
        assert_eq!(resolve(&root, "/"), Some(root.join("index.html")));
        assert_eq!(resolve(&root, "/css/app.css"), Some(root.join("css/app.css")));
        assert_eq!(resolve(&root, "/missing.txt"), None);
    }

    #[test]
    fn refuses_traversal() {
        let root = temp_site("traversal");
        assert_eq!(resolve(&root, "/../secret"), None);
        assert_eq!(resolve(&root, "/%2e%2e/secret"), None);
        assert_eq!(resolve(&root, "/css/../../x"), None);
    }

    #[test]
    fn serves_over_tcp_and_stops() {
        let root = temp_site("tcp");
        let port = crate::modules::common::server::free_port(18500);
        start("test-site", root, port).unwrap();
        let mut conn = TcpStream::connect(("127.0.0.1", port)).unwrap();
        conn.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut body = String::new();
        conn.read_to_string(&mut body).unwrap();
        assert!(body.starts_with("HTTP/1.1 200 OK"));
        assert!(body.contains("<h1>hi</h1>"));
        stop_and_wake("test-site", port);
        assert!(!is_serving("test-site"));
    }
}
