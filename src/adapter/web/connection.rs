//! The talk with one page of Chrome: send a command, then read until its answer.
//!
//! `headless_chrome` starts the browser and knows the commands, but its reader holds the connection for up to
//! 100 ms while every command waits for it. Here nobody else reads, so an answer takes as long as Chrome needs.

use std::{
    cell::{Cell, RefCell},
    io::ErrorKind,
    net::TcpStream,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use headless_chrome::{Browser, protocol::cdp::types::Method};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tungstenite::{Error, Message, WebSocket, protocol::WebSocketConfig};
use url::Url;

pub(super) struct Connection {
    socket: RefCell<WebSocket<TcpStream>>,
    last_id: Cell<u32>,
    /// How long a command may take that has no limit of its own.
    timeout: Duration,
}

/// Chrome said nothing in time.
#[derive(Debug)]
pub(super) struct NoAnswer;

impl std::fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Chrome does not answer")
    }
}

impl std::error::Error for NoAnswer {}

/// An answer, or an event, which has no `id`.
#[derive(Deserialize)]
struct Incoming {
    id: Option<u32>,
    #[serde(default)]
    result: Value,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
struct Refusal {
    message: String,
}

/// Chrome listens on `[::1]` when another program took its port on 127.0.0.1 just before.
fn connect(url: &Url) -> std::io::Result<TcpStream> {
    TcpStream::connect(url.socket_addrs(|| None)?.as_slice())
}

impl Connection {
    /// Talks to a new page of the browser.
    pub(super) fn open(browser: &Browser, timeout: Duration) -> Result<Self> {
        let page = browser.new_tab()?;
        let mut url = Url::parse(&browser.get_ws_url())?;
        url.set_path(&format!("/devtools/page/{}", page.get_target_id()));
        let stream = connect(&url).context("could not reach Chrome")?;
        stream.set_nodelay(true)?;
        // A picture is larger than the usual limits.
        let config = WebSocketConfig::default()
            .max_message_size(None)
            .max_frame_size(None);
        let (socket, _) =
            tungstenite::client::client_with_config(url.as_str(), stream, Some(config))
                .map_err(|error| anyhow::anyhow!("could not talk to Chrome: {error}"))?;
        Ok(Self {
            socket: RefCell::new(socket),
            last_id: Cell::new(0),
            timeout,
        })
    }

    pub(super) fn call<C: Method + Serialize>(&self, command: C) -> Result<C::ReturnObject> {
        self.call_within(command, self.timeout)
    }

    /// Fails with [`NoAnswer`] after `limit`. A later answer is passed over by the next call.
    pub(super) fn call_within<C: Method + Serialize>(
        &self,
        command: C,
        limit: Duration,
    ) -> Result<C::ReturnObject> {
        let deadline = Instant::now() + limit;
        let id = self.last_id.get() + 1;
        self.last_id.set(id);
        let mut socket = self.socket.borrow_mut();
        socket.send(Message::text(serde_json::to_string(
            &command.to_method_call(id),
        )?))?;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            ensure!(!left.is_zero(), NoAnswer);
            socket.get_ref().set_read_timeout(Some(left))?;
            let text = match socket.read() {
                Ok(Message::Text(text)) => text,
                Ok(Message::Close(_)) => bail!("Chrome closed the page"),
                Ok(_) => continue,
                // Out of time, or a signal came while waiting, such as a child that ended. The deadline decides.
                Err(Error::Io(error))
                    if matches!(
                        error.kind(),
                        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                    ) =>
                {
                    continue;
                }
                Err(error) => return Err(error).context("the connection to Chrome is lost"),
            };
            let answer: Incoming = serde_json::from_str(&text)?;
            if answer.id != Some(id) {
                continue;
            }
            if let Some(refusal) = answer.error {
                bail!(refusal.message);
            }
            return Ok(serde_json::from_value(answer.result)?);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn chrome_is_reached_on_both_of_its_addresses() {
        for address in ["127.0.0.1:0", "[::1]:0"] {
            let chrome = TcpListener::bind(address).unwrap();
            let url = format!("ws://{}/devtools/browser/1", chrome.local_addr().unwrap());
            assert!(connect(&Url::parse(&url).unwrap()).is_ok(), "{url}");
        }
    }
}
