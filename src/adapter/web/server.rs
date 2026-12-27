//! A static file server for one folder, on loopback only, unless it is opened to a phone. ES modules do not load from `file://`.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result, ensure};

use super::{phone::Phone, tape::Recorder};

/// Nobody else can reach the server.
const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// What goes in front of the game's own page.
enum Front {
    /// A person plays, and it is recorded.
    Recorder(Recorder),
    /// For a browser that can put no script into a page by itself.
    Script(String),
    /// A person plays on a phone, which tells how the game runs there.
    Phone(Phone),
}

/// Serves a folder until it is dropped.
pub struct StaticServer {
    root: PathBuf,
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
}

impl StaticServer {
    /// Port 0 takes any that is free.
    pub fn start(root: &Path, port: u16) -> Result<Self> {
        Self::with(root, HERE, port, None)
    }

    /// The same, but what a person does in the game is recorded.
    pub fn recording(root: &Path, port: u16, recorder: Recorder) -> Result<Self> {
        Self::with(root, HERE, port, Some(Arc::new(Front::Recorder(recorder))))
    }

    /// The same, with this script before any other in every page.
    pub(super) fn with_script(root: &Path, script: String) -> Result<Self> {
        Self::with(root, HERE, 0, Some(Arc::new(Front::Script(script))))
    }

    /// Open to everyone who can reach `address`, an address of this computer.
    pub fn for_phones(root: &Path, address: Ipv4Addr, port: u16, phone: Phone) -> Result<Self> {
        Self::with(
            root,
            address.into(),
            port,
            Some(Arc::new(Front::Phone(phone))),
        )
    }

    fn with(root: &Path, address: IpAddr, port: u16, front: Option<Arc<Front>>) -> Result<Self> {
        let root = root
            .canonicalize()
            .with_context(|| format!("no such folder: {}", root.display()))?;
        ensure!(
            root.join("index.html").is_file(),
            "{} has no index.html",
            root.display()
        );
        let listener = TcpListener::bind((address, port))
            .with_context(|| format!("port {port} is not free"))?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let (stopped, served) = (Arc::clone(&stop), root.clone());
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if stopped.load(Ordering::SeqCst) {
                    break;
                }
                let (root, front) = (served.clone(), front.clone());
                // A browser that hangs up mid-request is not our problem to report.
                thread::spawn(move || drop(respond(stream, &root, addr, front.as_deref())));
            }
        });
        Ok(Self { root, addr, stop })
    }

    pub fn root(&self) -> &Path {
        &self.root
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

fn not_found() -> (&'static str, &'static str, Vec<u8>) {
    ("404 Not Found", "text/plain", b"not found".to_vec())
}

fn respond(
    mut stream: TcpStream,
    root: &Path,
    addr: SocketAddr,
    front: Option<&Front>,
) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut lines = reader.by_ref().take(16 * 1024).lines();
    let request = lines.next().context("empty request")??;
    let (mut host, mut origin, mut length) = (None, None, 0);
    for line in lines {
        let line = line?;
        if line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        match name.to_ascii_lowercase().as_str() {
            "host" => host = Some(value.trim().to_owned()),
            "origin" => origin = Some(value.trim().to_owned()),
            "content-length" => length = value.trim().parse()?,
            _ => {}
        }
    }
    let mut words = request.split(' ');
    let (method, target) = (words.next(), words.next().unwrap_or("/"));
    // The Host check keeps a web page from reading the folder through a rebound DNS name.
    // `localhost` cannot be rebound: browsers never ask a name server for it.
    let ours = [addr.to_string(), format!("localhost:{}", addr.port())]
        .into_iter()
        .find(|name| host.as_ref() == Some(name));
    // Only the game's own page may write.
    let is_own_page = ours
        .as_ref()
        .is_some_and(|name| origin == Some(format!("http://{name}")));
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let (status, mime, body) = match (method, front) {
        (Some("GET"), Some(front)) if ours.is_some() && path == Recorder::SCRIPT => (
            "200 OK",
            "text/javascript; charset=utf-8",
            match front {
                Front::Recorder(recorder) => recorder.script(),
                Front::Script(script) => script.clone(),
                Front::Phone(_) => Phone::script().to_owned(),
            }
            .into_bytes(),
        ),
        (Some("POST"), Some(Front::Recorder(recorder)))
            if path == Recorder::TAPE && is_own_page =>
        {
            ensure!(length <= Recorder::LARGEST, "the tape is too long");
            let mut tape = String::new();
            reader.take(length).read_to_string(&mut tape)?;
            match recorder.save(query, tape) {
                Ok(text) => ("200 OK", "text/plain; charset=utf-8", text.into_bytes()),
                Err(error) => (
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    format!("{error:#}").into_bytes(),
                ),
            }
        }
        (Some("POST"), Some(Front::Phone(phone))) if path == Phone::READING && is_own_page => {
            ensure!(length <= Phone::LARGEST, "the reading is too long");
            let mut reading = String::new();
            reader.take(length).read_to_string(&mut reading)?;
            phone.take(&reading)?;
            ("200 OK", "text/plain", Vec::new())
        }
        (Some("GET"), _) if ours.is_some() => match resolve(root, target) {
            Some(file) => {
                let (mime, body) = (mime(&file), std::fs::read(&file)?);
                let body = match (front, String::from_utf8(body)) {
                    (Some(_), Ok(html)) if mime.starts_with("text/html") => {
                        Recorder::page(&html).into_bytes()
                    }
                    (_, Ok(text)) => text.into_bytes(),
                    (_, Err(other)) => other.into_bytes(),
                };
                ("200 OK", mime, body)
            }
            None => not_found(),
        },
        _ => not_found(),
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
        let port = server.addr.port();
        for ours in [server.addr.to_string(), format!("localhost:{port}")] {
            assert!(ask(&ours).starts_with("HTTP/1.1 200"), "{ours}");
        }
        for foreign in [
            "evil.example".to_owned(),
            format!("localhost.evil.example:{port}"),
        ] {
            assert!(ask(&foreign).starts_with("HTTP/1.1 404"), "{foreign}");
        }
    }
}
