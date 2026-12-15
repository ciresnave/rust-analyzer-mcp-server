//! Protocol behaviour of the built binary, spoken over stdio. rust-analyzer is
//! deliberately absent here: none of these need it.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Server {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rust-analyzer-mcp-server"))
            .env("RUST_ANALYZER_PATH", "no-such-rust-analyzer")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            stdin,
            stdout,
        }
    }

    fn send(&mut self, message: Value) {
        writeln!(self.stdin.as_mut().unwrap(), "{message}").unwrap();
    }

    /// Send a request and read the reply. Every stdout line must be a message.
    fn ask(&mut self, id: u32, method: &str, params: Value) -> Value {
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).expect(&line);
        assert_eq!(reply["id"], id, "{reply}");
        reply
    }

    fn initialize(&mut self, version: &str) -> Value {
        let reply = self.ask(
            1,
            "initialize",
            json!({
                "protocolVersion": version,
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "0"}
            }),
        );
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        reply
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn legacy_handshake_lists_and_calls_tools() {
    for version in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"] {
        let mut server = Server::start();
        let init = server.initialize(version);
        assert_eq!(init["result"]["protocolVersion"], version, "{init}");
        assert_eq!(
            init["result"]["serverInfo"]["name"],
            "rust-analyzer-mcp-server"
        );
        assert!(init["result"]["capabilities"]["tools"].is_object());

        let list = server.ask(2, "tools/list", json!({}));
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "get_diagnostics",
                "get_hover_info",
                "goto_definition",
                "find_references",
                "get_completions",
                "analyze_workspace",
            ]
        );

        // A failing tool is an `isError` result the model can read.
        let call = server.ask(
            3,
            "tools/call",
            json!({"name": "get_diagnostics", "arguments": {"file_path": "x.rs"}}),
        );
        assert_eq!(call["result"]["isError"], true, "{call}");
        let text = call["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("LSP client not initialized"), "{text}");
    }
}

#[test]
fn stateless_2026_07_28_requests_need_no_handshake() {
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {}
    });
    let mut server = Server::start();
    let found = server.ask(1, "server/discover", json!({"_meta": meta}));
    let versions = found["result"]["supportedVersions"].as_array().unwrap();
    assert!(versions.contains(&json!("2026-07-28")), "{found}");
    assert!(versions.contains(&json!("2025-11-25")), "{found}");
    assert!(found["result"]["instructions"].is_string(), "{found}");

    let list = server.ask(2, "tools/list", json!({"_meta": meta}));
    assert_eq!(list["result"]["resultType"], "complete", "{list}");
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 6);

    server.stdin = None;
    assert!(server.child.wait().unwrap().success());
}

#[test]
fn closing_stdin_ends_the_server() {
    let mut server = Server::start();
    server.initialize("2025-11-25");
    server.stdin = None;
    assert!(server.child.wait().unwrap().success());

    // Also with no `initialize` handshake at all.
    let mut server = Server::start();
    server.stdin = None;
    assert!(server.child.wait().unwrap().success());
}
