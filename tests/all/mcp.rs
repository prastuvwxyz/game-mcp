//! Talks to the built binary over stdio, the way an MCP client does.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use serde_json::{Value, json};

struct Client {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    id: u64,
}

impl Client {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut client = Self {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            id: 0,
        };
        client.request(
            "initialize",
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "0" } }),
        );
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        client
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let id = self.id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            assert!(
                self.output.read_line(&mut line).unwrap() > 0,
                "the server hung up"
            );
            let reply: Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == id {
                return reply["result"].clone();
            }
        }
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.request(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        )
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn an_agent_can_open_play_and_look() {
    let mut client = Client::start();
    let tools = client.request("tools/list", json!({}));
    let mut names: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "app", "close", "eval", "guide", "ideas", "inspect", "measure", "model", "open",
            "path", "play", "set", "speed", "sweep"
        ]
    );
    // Every agent pays for this list in every conversation.
    let size = tools["tools"].to_string().len();
    assert!(size < 8_000, "the tool list is {size} bytes");

    let early = client.call("play", json!({ "script": "step:1" }));
    assert_eq!(early["isError"], true);
    assert!(
        early["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("call open first")
    );

    let missing = client.call("model", json!({ "files": ["missing.glb"] }));
    assert_eq!(missing["isError"], true);

    let arena = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena");
    let opened = client.call("open", json!({ "target": arena, "seed": 7 }));
    assert_ne!(opened["isError"], true, "{opened}");

    let played = client.call("play", json!({ "script": "press:Enter step:120 shot:now" }));
    let report: Value =
        serde_json::from_str(played["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report["scene"], "play");
    assert_eq!(played["content"][1]["mimeType"], "image/png");

    let bot = json!({ "script": "bot:60 expect:hero.x>5", "bot": "return ['ArrowRight']" });
    let played = client.call("play", bot);
    let report: Value =
        serde_json::from_str(played["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        (&report["bot_steps"], &report["passed"]),
        (&json!(60), &json!(1))
    );

    let text = |reply: Value| reply["content"][0]["text"].as_str().unwrap().to_owned();
    assert!(text(client.call("inspect", json!({}))).contains("camera"));
    assert!(text(client.call("measure", json!({ "steps": 5 }))).contains("draw_calls"));
    assert_eq!(text(client.call("eval", json!({ "code": "1 + 1" }))), "2");
    assert!(text(client.call("guide", json!({}))).contains("online:"));

    // Forgotten, it is not left aside: the answer would be to another question.
    let choices = json!({ "target": arena, "script": "", "choices": ["Take", "Refuse"] });
    assert!(text(client.call("sweep", choices)).contains("`score` is missing"));

    assert_ne!(client.call("close", json!({}))["isError"], true);
    assert_eq!(
        client.call("play", json!({ "script": "" }))["isError"],
        true
    );
}
