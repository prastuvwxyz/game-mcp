//! A game that is open to the phones on the same Wi-Fi, and what they tell about it.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, UdpSocket},
    sync::{Mutex, PoisonError},
};

use anyhow::{Context, Result, bail, ensure};

use crate::domain::phone::{Reading, Visit};

/// More pages than this are not one person with a few phones.
const MOST_PAGES: usize = 50;

type Tell = Box<dyn Fn(&str) + Send + Sync>;

/// The measuring side of the server.
pub struct Phone {
    visits: Mutex<HashMap<u32, Visit>>,
    tell: Tell,
}

impl Phone {
    pub(super) const READING: &str = "/__game-mcp/phone";
    pub(super) const LARGEST: u64 = 2000;

    /// `tell` gets one line at a time.
    pub fn new(tell: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self {
            visits: Mutex::default(),
            tell: Box::new(tell),
        }
    }

    pub(super) fn script() -> &'static str {
        include_str!("page/phone.js")
    }

    /// Only numbers are taken from the page, so nothing it says can pass as words of this program.
    pub(super) fn take(&self, body: &str) -> Result<()> {
        let reading: Reading = serde_json::from_str(body)?;
        let lines = {
            let mut visits = self.visits.lock().unwrap_or_else(PoisonError::into_inner);
            ensure!(
                visits.len() < MOST_PAGES || visits.contains_key(&reading.page),
                "too many pages"
            );
            visits.entry(reading.page).or_default().take(&reading)
        };
        for line in lines {
            (self.tell)(&line);
        }
        Ok(())
    }
}

/// The address of this computer at home. Asks which way a packet would take, and sends none.
pub fn home_address() -> Result<Ipv4Addr> {
    const NONE: &str = "this computer is in no home network: connect it to the Wi-Fi of the phone";
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket
        .connect((Ipv4Addr::new(192, 0, 2, 1), 9))
        .context(NONE)?;
    match socket.local_addr()?.ip() {
        IpAddr::V4(it) if it.is_private() => Ok(it),
        // A VPN, or an address the whole internet can reach.
        _ => bail!(NONE),
    }
}
