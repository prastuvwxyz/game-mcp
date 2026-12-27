//! `kit/server/wallet.rs` as rules, and `examples/wallet`: bought twice, told twice, refunded, killed in between.

use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use game_mcp::{adapter::engine, domain::script::parse, port::OpenOptions};
use serde_json::{Value, json};

#[path = "../../kit/server/wallet.rs"]
#[allow(dead_code)]
mod rules;
use rules::{Done, Purse, Reason, Refusal, Wallet};

fn both(wallet: &Wallet) -> (i64, i64) {
    let [paid, free] = [Purse::Paid, Purse::Free].map(|it| wallet.balance("ann", it));
    (paid, free)
}

#[test]
fn every_act_counts_once() {
    let mut wallet = Wallet::default();
    assert_eq!(wallet.open("o1", "ann", 15_000, 100), Ok(Done::Now));
    assert_eq!(wallet.open("o1", "bob", 15_000, 100), Err(Refusal::KeyUsed));
    assert_eq!(wallet.paid("o1", 1), Err(Refusal::WrongAmount));
    assert_eq!(wallet.paid("o2", 15_000), Err(Refusal::NoSuchOrder));
    assert_eq!(wallet.paid("o1", 15_000), Ok(Done::Now));
    assert_eq!(wallet.paid("o1", 15_000), Ok(Done::Before));
    for expected in [Done::Now, Done::Before] {
        assert_eq!(wallet.give("ann", 10, Reason::AdReward, "v1"), Ok(expected));
    }
    assert_eq!(both(&wallet), (100, 10));

    // Given gems go first; the same wish twice buys once; the key serves no other wish.
    assert_eq!(wallet.buy("ann", "hat", 60, "k1"), Ok(Done::Now));
    assert_eq!(wallet.buy("ann", "hat", 60, "k1"), Ok(Done::Before));
    assert_eq!(wallet.buy("ann", "boat", 5, "k1"), Err(Refusal::KeyUsed));
    assert_eq!(
        wallet.buy("ann", "hat", 60, "k2"),
        Err(Refusal::AlreadyOwned)
    );
    // Another player may have chosen the same key.
    assert_eq!(wallet.buy("bob", "hat", 60, "k1"), Err(Refusal::NotEnough));
    assert_eq!(both(&wallet), (50, 0));
    assert!(wallet.audit());
}

#[test]
fn a_refund_takes_back_what_was_given() {
    let mut wallet = Wallet::default();
    for id in ["o1", "o2", "o3"] {
        wallet.open(id, "ann", 15_000, 100).unwrap();
    }
    wallet.paid("o1", 15_000).unwrap();
    wallet.buy("ann", "hat", 60, "k1").unwrap();
    assert_eq!(wallet.refunded("o1"), Ok(Done::Now));
    assert_eq!(wallet.refunded("o1"), Ok(Done::Before));
    // A late "paid" does not give the gems again.
    assert_eq!(wallet.paid("o1", 15_000), Ok(Done::Before));
    assert_eq!(both(&wallet), (-60, 0));

    // Until it is made good nothing can be bought, not even with given gems.
    wallet.give("ann", 100, Reason::Quest, "q1").unwrap();
    assert_eq!(wallet.buy("ann", "boat", 5, "k2"), Err(Refusal::Owes));
    wallet.paid("o2", 15_000).unwrap();
    assert_eq!(wallet.buy("ann", "boat", 5, "k2"), Ok(Done::Now));

    // The refund overtakes the payment: nothing was given, and nothing is.
    wallet.refunded("o3").unwrap();
    assert_eq!(wallet.paid("o3", 15_000), Ok(Done::Before));
    assert_eq!(both(&wallet), (40, 95));
    assert!(wallet.audit());
}

/// The example, built by `cargo test` beside this test.
fn program() -> PathBuf {
    let path = Path::new(env!("CARGO_BIN_EXE_game-mcp")).with_file_name("examples/wallet");
    assert!(path.is_file(), "first: cargo build --example wallet");
    path
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        drop(self.0.kill());
        drop(self.0.wait());
    }
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

fn start(port: u16, journal: &Path) -> Server {
    let child = Command::new(program())
        .args([&port.to_string(), journal.to_str().unwrap()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let server = Server(child);
    let begin = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(begin.elapsed() < Duration::from_secs(10), "no server");
        thread::sleep(Duration::from_millis(20));
    }
    server
}

fn ask(port: u16, path: &str, token: &str, body: &Value) -> Value {
    let body = body.to_string();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nX-Player: ann\r\nX-Callback-Token: {token}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap()
}

#[test]
fn twenty_at_once_and_a_killed_server_change_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let journal = folder.path().join("wallet.jsonl");
    let port = free_port();
    let server = start(port, &journal);
    let order = json!({ "pack": "chest", "id": "o1" });
    ask(port, "/api/order", "", &order);

    // Only the bank may say "paid", and only the right sum.
    let message = json!({ "id": "o1", "amount": 65_000, "state": "PAID" });
    let refused = ask(port, "/hook/payment", "a guess", &message);
    assert_eq!(refused["error"], "there is no such order");
    let less = json!({ "id": "o1", "amount": 1, "state": "PAID" });
    let refused = ask(port, "/hook/payment", "only-for-the-example", &less);
    assert!(refused["error"].as_str().unwrap().contains("price"));

    let at_once = |path: &'static str, token: &'static str, body: Value| {
        let all: Vec<_> = (0..20)
            .map(|_| (path, token, body.clone()))
            .map(|(path, token, body)| thread::spawn(move || ask(port, path, token, &body)))
            .collect();
        let answers = all.into_iter().map(|it| it.join().unwrap());
        answers.filter(|it| it["again"] == false).count()
    };
    let bank = "only-for-the-example";
    assert_eq!(at_once("/hook/payment", bank, message), 1);
    let wish = json!({ "thing": "hat", "id": "k1" });
    assert_eq!(at_once("/api/buy", "", wish), 1);
    let before = ask(port, "/api/me", "", &json!({}));
    assert_eq!(
        json!([before["paid"], before["owned"]]),
        json!([380, ["hat"]])
    );

    // Killed, with half a line at the end of the journal.
    drop(server);
    let mut text = fs::read_to_string(&journal).unwrap();
    text += r#"{"act":"refun"#;
    fs::write(&journal, text).unwrap();
    let server = start(port, &journal);
    assert_eq!(ask(port, "/api/me", "", &json!({})), before);

    // What is not an object harms nobody, and what comes after the half line is kept too.
    assert!(ask(port, "/api/buy", "", &json!([1]))["error"].is_string());
    let wish = json!({ "thing": "scarf", "id": "k2" });
    assert_eq!(ask(port, "/api/buy", "", &wish)["again"], false);
    let before = ask(port, "/api/me", "", &json!({}));
    drop(server);
    let _server = start(port, &journal);
    assert_eq!(ask(port, "/api/me", "", &json!({})), before);
    assert_eq!(before["owned"].as_array().unwrap().len(), 2);
}

#[test]
fn the_page_buys_once_whatever_happens_to_the_line() {
    let folder = tempfile::tempdir().unwrap();
    let port = free_port();
    let url = format!("http://127.0.0.1:{port}/");
    let journal = folder.path().join("wallet.jsonl");
    let options = OpenOptions {
        server: Some(format!(
            "'{}' {port} '{}'",
            program().display(),
            journal.display()
        )),
        ..OpenOptions::default()
    };
    let game = engine::open(&url, &options).unwrap();
    let play = |script: &str| {
        let report = game.play(&parse(script).unwrap()).unwrap().0;
        assert!(report.is_clean(), "{report:?}");
        report.state
    };
    // Two hasty fingers, then a refund that the bank tells twice.
    let state = play(
        "until:scene=shop layout click:Chest until:scene=bank layout click:Pay+Rp until:paid=500 \
         click:Scarf click:Scarf until:owned.length=1 click:Star+hat until:owned.length=2 \
         wait:200 expect:paid=320 click:Ask+money+back until:paid=-180",
    );
    assert_eq!(state["lines"], 4);
    // The line is gone while buying: the wish waits, and is fulfilled once.
    let state = play(
        "click:Chest until:scene=bank click:Pay+Rp until:paid=320 net:offline click:Lantern \
         until:waiting=1 wait:300 net:online until:waiting=0 until:owned.length=3 expect:paid=70",
    );
    assert_eq!(state["owned"], json!(["scarf", "hat", "lantern"]));
    // The server is killed and started again; the page is loaded again.
    play(
        "until:scene=shop keep:paid keep:owned.length restart:200 reload until:scene=shop \
         keep:paid keep:owned.length expect:paid=70",
    );
}
