//! The Lantern Fox: a page that sells things for gems, and gems for (pretend) money, with a server that decides.
//!
//!     cargo run --example wallet            then open http://127.0.0.1:8088/
//!
//! It shows how the parts fit: kit/server/wallet.rs has the rules, every accepted act is written to a file before it is
//! answered, and the bank sends its message twice on purpose. For a real game take a web framework, PostgreSQL
//! (kit/server/wallet.sql) and a login; here whoever knows the name of a player is that player.

#[path = "../../kit/server/wallet.rs"]
#[allow(dead_code)]
mod wallet;

use std::{
    env,
    error::Error,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process,
    sync::Mutex,
    thread,
    time::Duration,
};

use serde_json::{Value, json};
use wallet::{Done, OrderState, Purse, Reason, Refusal, Wallet};

/// Rupiah and gems. The client sends a name; what it costs is written here.
const PACKS: [(&str, i64, i64); 3] = [
    ("pouch", 15_000, 100),
    ("chest", 65_000, 500),
    ("cart", 119_000, 1000),
];
const THINGS: [(&str, i64); 4] = [
    ("scarf", 60),
    ("hat", 120),
    ("lantern", 250),
    ("wings", 600),
];
const AD_GEMS: i64 = 10;
const LARGEST: usize = 16 * 1024;

/// What only the bank knows. A real one signs each message; then compare the signature, in constant time.
struct Shop {
    wallet: Wallet,
    /// Every accepted act, in order. Reading them again gives the same wallet.
    journal: File,
    secret: String,
}

type Answer = Result<Value, Refusal>;

fn text<'a>(act: &'a Value, name: &str) -> &'a str {
    act[name].as_str().unwrap_or_default()
}

/// One act on the wallet. Used for a new request and, at the start, for each line of the journal.
fn apply(wallet: &mut Wallet, act: &Value) -> Result<Done, Refusal> {
    let (player, id) = (text(act, "player"), text(act, "id"));
    match text(act, "act") {
        "order" => {
            let (_, price, gems) = PACKS
                .into_iter()
                .find(|it| it.0 == text(act, "pack"))
                .ok_or(Refusal::NoSuchOrder)?;
            wallet.open(id, player, price, gems)
        }
        "paid" => wallet.paid(id, act["amount"].as_i64().unwrap_or(0)),
        "refunded" => wallet.refunded(id),
        "ad" => wallet.give(player, AD_GEMS, Reason::AdReward, id),
        "buy" => {
            let (thing, price) = THINGS
                .into_iter()
                .find(|it| it.0 == text(act, "thing"))
                .ok_or(Refusal::NoSuchOrder)?;
            wallet.buy(player, thing, price, id)
        }
        _ => Err(Refusal::NoSuchOrder),
    }
}

impl Shop {
    fn open(path: &str, secret: String) -> Result<Self, Box<dyn Error>> {
        let mut wallet = Wallet::default();
        let mut journal = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path)?;
        let mut text = String::new();
        journal.read_to_string(&mut text)?;
        // A crash can cut the last line. It was never answered, and has to go: the next one would stick to it.
        let whole = text.rfind('\n').map_or(0, |end| end + 1);
        journal.set_len(whole as u64)?;
        // Any other line that cannot be read is damage, and a person has to look.
        for line in text[..whole].lines() {
            let act = serde_json::from_str(line)?;
            apply(&mut wallet, &act).map_err(|it| it.to_string())?;
        }
        if !wallet.audit() {
            return Err("the balances are not the sum of the entries".into());
        }
        Ok(Self {
            wallet,
            journal,
            secret,
        })
    }

    /// Decide, write down, then answer. In a database all three are one transaction.
    fn act(&mut self, act: &Value) -> Answer {
        let done = apply(&mut self.wallet, act)?;
        if done == Done::Now {
            // Without the line the act would be gone after a restart: better no server than a wrong one.
            let line = format!("{act}\n");
            let written = self.journal.write_all(line.as_bytes());
            if let Err(error) = written.and_then(|()| self.journal.sync_data()) {
                eprintln!("the journal cannot be written: {error}");
                process::exit(1);
            }
        }
        Ok(json!({ "again": done == Done::Before }))
    }

    fn me(&self, player: &str) -> Value {
        let wallet = &self.wallet;
        let book: Vec<_> = wallet
            .entries(player)
            .rev()
            .take(12)
            .map(|it| json!({ "amount": it.amount, "reason": format!("{:?}", it.reason), "for": it.reference, "paid": it.purse == Purse::Paid }))
            .collect();
        json!({ "paid": wallet.balance(player, Purse::Paid), "free": wallet.balance(player, Purse::Free), "owned": wallet.owned(player), "book": book })
    }

    fn answer(&mut self, path: &str, player: &str, secret: &str, body: &Value) -> Answer {
        let act = |name: &str| {
            let mut act = body.clone();
            act["act"] = name.into();
            // Never from the body: that would let one player act for another.
            act["player"] = player.into();
            act
        };
        match path {
            // A page of another site can post here too, but not with a header of its own.
            _ if player.is_empty() && !path.starts_with("/hook/") => Err(Refusal::NoSuchOrder),
            "/api/me" => Ok(self.me(player)),
            "/api/order" => self.act(&act("order")),
            "/api/buy" => self.act(&act("buy")),
            // From the ad network and from the bank, not from the page.
            "/hook/ad" | "/hook/payment" if secret != self.secret => Err(Refusal::NoSuchOrder),
            "/hook/ad" => self.act(&act("ad")),
            "/hook/payment" if body["state"] == "REFUNDED" => self.act(&act("refunded")),
            "/hook/payment" => self.act(&act("paid")),
            // The pretend bank and ad network. They know the secret, and say everything twice.
            "/bank/pay" | "/bank/refund" => {
                let id = text(body, "id");
                let order = self.wallet.order(id).ok_or(Refusal::NoSuchOrder)?;
                let state = if path == "/bank/pay" {
                    "PAID"
                } else {
                    "REFUNDED"
                };
                let message = json!({ "id": id, "amount": order.price, "state": state });
                let secret = self.secret.clone();
                self.answer("/hook/payment", player, &secret, &message)?;
                self.answer("/hook/payment", player, &secret, &message)
            }
            "/bank/ad" => {
                let secret = self.secret.clone();
                self.answer("/hook/ad", player, &secret, body)?;
                self.answer("/hook/ad", player, &secret, body)
            }
            "/api/orders" => {
                let id = text(body, "id");
                let order = self.wallet.order(id).filter(|it| it.player == player);
                let state = order.map(|it| match it.state {
                    OrderState::Open => "open",
                    OrderState::Paid => "paid",
                    OrderState::Refunded => "refunded",
                });
                Ok(json!({ "state": state }))
            }
            _ => Err(Refusal::NoSuchOrder),
        }
    }
}

const FILES: [(&str, &str, &str); 3] = [
    ("/", "text/html", include_str!("index.html")),
    ("/main.js", "text/javascript", include_str!("main.js")),
    ("/fox.js", "text/javascript", include_str!("fox.js")),
];

fn respond(mut stream: TcpStream, shop: &Mutex<Shop>) -> Result<(), Box<dyn Error>> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut input = BufReader::new(stream.try_clone()?).take(LARGEST as u64);
    let mut line = String::new();
    input.read_line(&mut line)?;
    let path = line.split(' ').nth(1).unwrap_or("/").to_owned();
    let path = path.split('?').next().unwrap_or("/");
    let (mut length, mut player, mut secret) = (0, String::new(), String::new());
    loop {
        let mut header = String::new();
        if input.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        let (name, value) = header.split_once(':').unwrap_or_default();
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.trim().parse()?,
            "x-player" => value.trim().clone_into(&mut player),
            "x-callback-token" => value.trim().clone_into(&mut secret),
            _ => {}
        }
    }
    if length > LARGEST {
        return Err("too large".into());
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    let (status, kind, text) = if let Some(file) = FILES.iter().find(|it| it.0 == path) {
        ("200 OK", file.1, file.2.to_owned())
    } else {
        let body = serde_json::from_slice(&body)
            .ok()
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        let answer = shop
            .lock()
            .expect("no act panics")
            .answer(path, &player, &secret, &body);
        match answer {
            Ok(it) => ("200 OK", "application/json", it.to_string()),
            Err(it) => {
                let why = json!({ "error": it.to_string() });
                ("409 Conflict", "application/json", why.to_string())
            }
        }
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{text}",
        text.len()
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let port = env::args().nth(1).unwrap_or_else(|| "8088".into());
    let path = env::args().nth(2).unwrap_or_else(|| "wallet.jsonl".into());
    let secret = env::var("CALLBACK_TOKEN").unwrap_or_else(|_| "only-for-the-example".into());
    let shop: &'static Mutex<Shop> = Box::leak(Box::new(Mutex::new(Shop::open(&path, secret)?)));
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    println!("http://127.0.0.1:{port}/  ({path})");
    for stream in listener.incoming().flatten() {
        // A browser that hangs up is not our problem to report.
        thread::spawn(move || drop(respond(stream, shop)));
    }
    Ok(())
}
