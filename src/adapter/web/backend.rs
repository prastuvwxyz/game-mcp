//! The game's own server, started for a test, so the test can also take it away.

use std::{
    cell::RefCell,
    net::{TcpStream, ToSocketAddrs},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use url::Url;

use super::leash::Leash;

const START_TIMEOUT: Duration = Duration::from_secs(30);

/// Runs until it is dropped.
pub struct Backend {
    command: String,
    /// Where it answers when it is ready.
    address: (String, u16),
    process: RefCell<(Leash, Child)>,
}

impl Backend {
    /// `command` is one line for the shell, `url` an address the server answers at.
    pub fn start(command: &str, url: &str) -> Result<Self> {
        let url = Url::parse(url)
            .context("with a server the target is its address, such as http://localhost:8080/")?;
        let host = url.host_str().context("the address has no host")?;
        let port = url
            .port_or_known_default()
            .context("the address has no port")?;
        let address = (host.trim_matches(['[', ']']).to_owned(), port);
        ensure!(
            !answers(&address),
            "something answers at {url} already; stop it first, or leave out --server"
        );
        let process = run(command)?;
        let backend = Self {
            command: command.to_owned(),
            address,
            process: RefCell::new(leashed(process)),
        };
        backend.wait_until_ready()?;
        Ok(backend)
    }

    /// As when it crashes: at once, without a goodbye.
    pub fn stop(&self) -> Result<()> {
        let (_, process) = &mut *self.process.borrow_mut();
        process.kill()?;
        process.wait()?;
        Ok(())
    }

    pub fn start_again(&self) -> Result<()> {
        *self.process.borrow_mut() = leashed(run(&self.command)?);
        self.wait_until_ready()
    }

    fn wait_until_ready(&self) -> Result<()> {
        let started = Instant::now();
        while !answers(&self.address) {
            let ended = self.process.borrow_mut().1.try_wait()?;
            ensure!(
                ended.is_none(),
                "the server ended at once: {}",
                self.command
            );
            ensure!(
                started.elapsed() < START_TIMEOUT,
                "the server does not answer at port {}",
                self.address.1
            );
            thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        // It may have ended by itself.
        drop(self.stop());
    }
}

fn leashed(process: Child) -> (Leash, Child) {
    (Leash::on(process.id()), process)
}

fn answers((host, port): &(String, u16)) -> bool {
    (host.as_str(), *port)
        .to_socket_addrs()
        .is_ok_and(|mut found| {
            found.any(|at| TcpStream::connect_timeout(&at, Duration::from_millis(300)).is_ok())
        })
}

fn run(command: &str) -> Result<Child> {
    // `exec`: the shell becomes the server, so stopping it stops the server.
    Command::new("sh")
        .args(["-c", &format!("exec {command}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .with_context(|| format!("could not start {command}"))
}
