//! A static file server for one folder, on loopback only. ES modules do not load from `file://`.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result, ensure};

/// Serves a folder until it is dropped.
pub struct StaticServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
}

impl StaticServer {
    /// Port 0 takes any that is free.
    pub fn start(root: &Path, port: u16) -> Result<Self> {
        let root = root
            .canonicalize()
            .with_context(|| format!("no such folder: {}", root.display()))?;
        ensure!(
            root.join("index.html").is_file(),
            "{} has no index.html",
            root.display()
        );
        let listener = TcpListener::bind(("127.0.0.1", port))
            .with_context(|| format!("port {port} is not free"))?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if stopped.load(Ordering::SeqCst) {
                    break;
                }
                let root = root.clone();
                // A browser that hangs up mid-request is not our problem to report.
                thread::spawn(move || drop(respond(stream, &root, addr)));
            }
        });
        Ok(Self { addr, stop })
    }

    pub fn url(&self) -> String {
        format!("http://{}/", self.addr)
    }
}

impl Drop for StaticServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wakes the blocked accept() so the thread sees the flag.
        drop(TcpStream::connect(self.addr));
    }
}

fn respond(mut stream: TcpStream, root: &Path, addr: SocketAddr) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut lines = BufReader::new(stream.try_clone()?.take(16 * 1024)).lines();
    let request = lines.next().context("empty request")??;
    let mut host = None;
    for line in lines {
        let line = line?;
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("host")
        {
            host = Some(value.trim().to_owned());
        }
    }
    let mut words = request.split(' ');
    let (method, target) = (words.next(), words.next().unwrap_or("/"));
    // The Host check keeps a web page from reading the folder through a rebound DNS name.
    let file = (method == Some("GET") && host == Some(addr.to_string()))
        .then(|| resolve(root, target))
        .flatten();
    let (status, mime, body) = match file {
        Some(path) => ("200 OK", mime(&path), std::fs::read(&path)?),
        None => ("404 Not Found", "text/plain", b"not found".to_vec()),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    Ok(())
}

/// The file a request names, or `None` when it is missing, outside `root` (symlinks included), or
/// hidden: `.env` and `.git` are never part of a game.
fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let path = target.split(['?', '#']).next()?;
    let path = percent_decode(path)?;
    let path = root.join(path.trim_start_matches('/'));
    let path = if path.is_dir() {
        path.join("index.html")
    } else {
        path
    };
    let path = path.canonicalize().ok()?;
    let hidden = path
        .strip_prefix(root)
        .ok()?
        .components()
        .any(|part| part.as_os_str().to_string_lossy().starts_with('.'));
    (!hidden && path.is_file()).then_some(path)
}

fn percent_decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    // A loop, not a map: one escape consumes three bytes.
    while let Some(byte) = bytes.next() {
        out.push(if byte == b'%' {
            let digit = |b: Option<u8>| (b? as char).to_digit(16);
            (digit(bytes.next())? * 16 + digit(bytes.next())?) as u8
        } else {
            byte
        });
    }
    String::from_utf8(out).ok()
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "gltf" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "glb" => "model/gltf-binary",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/arena")
            .canonicalize()
            .unwrap()
    }

    #[test]
    fn serves_only_files_inside_the_folder() {
        let root = arena();
        assert_eq!(resolve(&root, "/?seed=1"), Some(root.join("index.html")));
        assert_eq!(resolve(&root, "/rules%2ejs"), Some(root.join("rules.js")));
        for outside in [
            "/../../Cargo.toml",
            "/%2e%2e/%2e%2e/Cargo.toml",
            "//etc/hosts",
            "/missing.js",
            "/%zz",
        ] {
            assert_eq!(resolve(&root, outside), None, "{outside}");
        }
    }

    #[test]
    fn hidden_files_are_not_served() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        std::fs::create_dir(root.join(".git")).unwrap();
        for file in ["index.html", ".env", ".git/config"] {
            std::fs::write(root.join(file), "x").unwrap();
        }
        assert!(resolve(&root, "/index.html").is_some());
        assert_eq!(resolve(&root, "/.env"), None);
        assert_eq!(resolve(&root, "/%2egit/config"), None);
    }

    #[test]
    fn refuses_a_foreign_host_name() {
        let server = StaticServer::start(&arena(), 0).unwrap();
        let ask = |host: &str| {
            let mut stream = TcpStream::connect(server.addr).unwrap();
            write!(stream, "GET / HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            reply
        };
        assert!(ask(&server.addr.to_string()).starts_with("HTTP/1.1 200"));
        assert!(ask("evil.example").starts_with("HTTP/1.1 404"));
    }
}
