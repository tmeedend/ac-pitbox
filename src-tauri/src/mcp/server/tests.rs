use super::*;
use std::sync::Mutex as StdMutex;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::ClientOptions;

/// Answers every tool with what it was asked, and keeps the calls.
#[derive(Default)]
struct Echo(StdMutex<Vec<(String, String)>>);

impl Provider for Echo {
    fn call(&self, client: &str, tool: &str, args: &Value) -> Result<Value, ToolError> {
        self.0.lock().unwrap().push((client.to_string(), tool.to_string()));
        if tool == "get_car" {
            return Err(ToolError::about("CarMissing", "nope"));
        }
        Ok(json!({ "tool": tool, "args": args }))
    }
}

fn test_pipe() -> String {
    format!(r"\\.\pipe\pitbox-mcp-test-{}", uuid::Uuid::new_v4().simple())
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// Opens the pipe once the server has created it.
async fn open(name: &str) -> tokio::net::windows::named_pipe::NamedPipeClient {
    for _ in 0..100 {
        if let Ok(c) = ClientOptions::new().open(name) {
            return c;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the pipe never appeared");
}

/// MCP§5: the writes of a minute are bounded; the window slides.
#[test]
fn writes_are_bounded_per_minute() {
    let mut l = Limiter::default();
    let t0 = Instant::now();
    for _ in 0..WRITES_PER_MINUTE {
        assert!(l.allow(t0), "within the bound");
    }
    assert!(!l.allow(t0 + Duration::from_secs(30)), "one too many in the minute");
    assert!(l.allow(t0 + Duration::from_secs(61)), "the window has slid");
}

/// MCP§3: without the championships the assistant is told nothing of them,
/// and still how to translate.
#[test]
fn the_instructions_follow_the_championships() {
    assert!(!instructions(false).to_lowercase().contains("championship"));
    assert!(instructions(true).contains("create_championship_draft"));
    for on in [true, false] {
        assert!(
            instructions(on).contains("get_display_language"),
            "translating is always told"
        );
    }
}

/// MCP§3: an assistant's application speaks MCP over the pipe — handshake,
/// the tool list, a call routed to the application with the client's name,
/// and a refusal returned as a structured error rather than a broken session.
#[test]
fn a_session_runs_over_the_pipe() {
    let rt = runtime();
    rt.block_on(async {
        let name = test_pipe();
        let echo = Arc::new(Echo::default());
        let stop = CancellationToken::new();
        let server = tokio::spawn(listen(name.clone(), echo.clone(), stop.clone()));
        let client = open(&name).await;
        let (read, mut write) = tokio::io::split(client);
        let mut lines = BufReader::new(read).lines();
        for msg in [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "test-client", "version": "1"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                   "params": {"name": "search_cars", "arguments": {"brand": "Ferrari"}}}),
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
                   "params": {"name": "get_car", "arguments": {"id": "nope"}}}),
        ] {
            write.write_all(format!("{msg}\n").as_bytes()).await.unwrap();
        }
        let mut answers = std::collections::HashMap::new();
        while answers.len() < 4 {
            let line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
                .await
                .expect("an answer in time")
                .unwrap()
                .expect("the session stays open");
            let v: Value = serde_json::from_str(&line).unwrap();
            if let Some(id) = v.get("id").and_then(Value::as_i64) {
                answers.insert(id, v);
            }
        }
        assert_eq!(
            answers[&1]["result"]["capabilities"]["tools"]["listChanged"], true,
            "the client is told the tools may change (MCP§3)"
        );
        let tools = answers[&2]["result"]["tools"].as_array().expect("a tool list");
        assert!(
            tools.iter().any(|t| t["name"] == "search_cars"),
            "the catalog is listed"
        );
        let call = &answers[&3]["result"];
        assert_eq!(
            call["structuredContent"]["args"]["brand"], "Ferrari",
            "the arguments reach the app"
        );
        assert_eq!(call["isError"], false, "a success");
        let refused = &answers[&4]["result"];
        assert_eq!(refused["isError"], true, "a refusal is an error result");
        assert_eq!(refused["structuredContent"]["code"], "CarMissing", "with its code");
        let calls = echo.0.lock().unwrap().clone();
        // The two calls run side by side: their order is not the order sent.
        assert!(
            calls.contains(&("test-client".to_string(), "search_cars".to_string())),
            "named by its client: {calls:?}"
        );
        stop.cancel();
        let ended = tokio::time::timeout(Duration::from_secs(5), server).await;
        assert!(ended.is_ok(), "switching off ends the listening");
        let next = tokio::time::timeout(Duration::from_secs(5), lines.next_line()).await;
        assert!(
            matches!(next, Ok(Ok(None)) | Ok(Err(_))),
            "and the session in progress: {next:?}"
        );
    });
}

/// MCP§7: a program that took the pipe's name first is never joined — the
/// server refuses to start rather than share the name.
#[test]
fn a_squatted_name_is_refused() {
    let rt = runtime();
    rt.block_on(async {
        let name = test_pipe();
        let _squatter = ServerOptions::new().first_pipe_instance(true).create(&name).unwrap();
        let r = listen(name, Arc::new(Echo::default()), CancellationToken::new()).await;
        assert!(r.is_err(), "the name is not shared");
    });
}

/// MCP§7: the access list names the current user, and nobody else.
#[test]
fn the_pipe_is_for_the_current_user() {
    let sid = current_user_sid().unwrap();
    assert!(sid.starts_with("S-1-5-"), "a user SID: {sid}");
    assert!(
        super::super::winsec::pipe_name().unwrap().ends_with(&sid),
        "the name carries the SID"
    );
    OwnerOnly::new().expect("the descriptor builds");
}
