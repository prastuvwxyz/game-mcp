//! Ends a program we started when we are gone, also when we were killed and could not say goodbye.

use std::process::{Child, Command, Stdio};

/// A small shell holds the other end of a pipe. The system closes ours whatever ends us.
pub(super) struct Leash(Option<Child>);

impl Leash {
    /// Without a shell there is no leash; the program is still ended in the usual way.
    pub(super) fn on(process: u32) -> Self {
        // Ctrl-C reaches this shell too, and it must outlive us.
        let wait = r#"trap '' INT TERM HUP; read -r _; kill -9 "$0""#;
        let shell = Command::new("sh")
            .args(["-c", wait, &process.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        Self(shell.ok())
    }
}

impl Drop for Leash {
    fn drop(&mut self) {
        // Before the pipe closes: whoever owns the program ends it now.
        if let Some(shell) = &mut self.0 {
            drop(shell.kill());
            drop(shell.wait());
        }
    }
}
