//! `pitbox-mcp`: the bridge an AI client launches (docs/SPEC-mcp.md, MCP§3).
//!
//! Claude Desktop, the ChatGPT desktop app or Gemini CLI start this program
//! and speak MCP on its standard input and output. It knows next to nothing
//! of the protocol: it relays lines to the named pipe that Pit Box serves, and
//! Pit Box answers — the tools, their descriptions, every answer. An older
//! bridge keeps working with every Pit Box after it; the installer may fail to
//! replace it while a client keeps it running (mcp-research.md §4), and Claude
//! Desktop runs its own copy. Pit Box tells when the one calling it is older
//! than the one it ships (MCP§3).
//!
//! **Pit Box closing is not the end of the session** (MCP§3): an update
//! closes it, and so does the user. The bridge keeps the client's handshake
//! (`initialize`, then `notifications/initialized`); at the next request it
//! waits for Pit Box's pipe, replays the handshake to the new Pit Box — the
//! answer is the client's no more —, tells the client the tools may have
//! changed (`notifications/tools/list_changed`), then relays the request. It
//! never starts a Pit Box that went away: one closed by an update would be
//! started under the installer's feet.
//!
//! Before relaying anything it checks the process serving the pipe is the
//! `pitbox.exe` beside it (MCP§7). When no pipe answers it starts that Pit Box,
//! and waits — under the ten seconds the ChatGPT desktop app gives a server to
//! start. When there is still no pipe (the connector is off) or the pipe is
//! not Pit Box's, it answers every request with an error the assistant can
//! read out, rather than leave the client waiting.
//!
//! Diagnostics go to standard error, which the AI clients keep in their logs.

#[path = "../mcp/winsec.rs"]
mod winsec;

use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
use windows::Win32::Foundation::{ERROR_PIPE_BUSY, HANDLE};
use windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, DETACHED_PROCESS};

use winsec::os_err;

/// How long a Pit Box just started gets to open its pipe: under the ten
/// seconds of the ChatGPT desktop app (`startup_timeout_sec`).
const START_WAIT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(100);

/// Why the bridge cannot relay: said to the assistant on every request.
const OFF: &str = "Pit Box's AI connector is turned off, or Pit Box could not be started. \
Ask the user to turn it on in Pit Box (Settings > AI connector).";
const NOT_PITBOX: &str = "The pipe this bridge opened is not served by Pit Box; nothing was sent.";
const BUSY: &str = "Pit Box did not accept the connection in time.";
const CLOSED: &str = "Pit Box was closed. Ask the user to open it again: the connector comes back by itself.";

/// Said to the client once Pit Box is back: a newer one may serve other tools.
const LIST_CHANGED: &str = r#"{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}"#;

/// The executable of the process serving the pipe this handle is a client of.
fn server_image(pipe: HANDLE) -> io::Result<PathBuf> {
    let mut pid = 0u32;
    // SAFETY: `pipe` is a live client handle.
    unsafe { GetNamedPipeServerProcessId(pipe, &mut pid) }.map_err(os_err)?;
    winsec::process_image(pid)
}

/// Two paths to the same executable, Windows-style: case is no difference.
fn same_exe(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        std::fs::canonicalize(p)
            .unwrap_or_else(|_| p.to_path_buf())
            .to_string_lossy()
            .to_lowercase()
    };
    norm(a) == norm(b)
}

fn running(pitbox: &Path) -> bool {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes()
        .values()
        .any(|p| p.exe().is_some_and(|exe| same_exe(exe, pitbox)))
}

/// Starts Pit Box apart from the client: closing the AI client must not
/// close Pit Box with it, hence out of its job when the job allows it.
fn launch(pitbox: &Path) {
    let spawn = |flags: u32| {
        std::process::Command::new(pitbox)
            .creation_flags(flags)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    let detached = DETACHED_PROCESS.0;
    if let Err(e) = spawn(detached | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| spawn(detached)) {
        eprintln!("pitbox-mcp: could not start {} ({e})", pitbox.display());
    }
}

fn open(name: &str) -> io::Result<NamedPipeClient> {
    // Identification only: a server that squatted the name cannot act as the
    // bridge's user.
    ClientOptions::new()
        .security_qos_flags(SECURITY_IDENTIFICATION.0)
        .open(name)
}

enum Outcome {
    Relay(NamedPipeClient),
    Refuse(&'static str),
}

/// The pipe, once its server is known to be the Pit Box beside the bridge.
/// `may_start`: start Pit Box when it is not running — only until the session
/// first reached it.
async fn connect(name: &str, pitbox: &Path, may_start: bool) -> Outcome {
    let mut deadline: Option<Instant> = None;
    loop {
        match open(name) {
            Ok(pipe) => {
                let server = server_image(HANDLE(pipe.as_raw_handle()));
                return match server {
                    Ok(exe) if same_exe(&exe, pitbox) => Outcome::Relay(pipe),
                    other => {
                        eprintln!("pitbox-mcp: the pipe is served by {other:?}, not {}", pitbox.display());
                        Outcome::Refuse(NOT_PITBOX)
                    }
                };
            }
            // Every instance taken: wait for one, but not past the deadline.
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) => match deadline {
                Some(d) if Instant::now() >= d => return Outcome::Refuse(BUSY),
                Some(_) => {}
                None => deadline = Some(Instant::now() + START_WAIT),
            },
            Err(_) => match deadline {
                // Never came back: closed, rather than "off", once the session
                // had reached it.
                Some(d) if Instant::now() >= d => return Outcome::Refuse(if may_start { OFF } else { CLOSED }),
                Some(_) => {}
                // A Pit Box that runs without a pipe has its connector off:
                // starting a second one would not change that.
                None if running(pitbox) => return Outcome::Refuse(OFF),
                // Gone since the session began: waited for, never started.
                None if !may_start => deadline = Some(Instant::now() + START_WAIT),
                None => {
                    launch(pitbox);
                    deadline = Some(Instant::now() + START_WAIT);
                }
            },
        }
        tokio::time::sleep(POLL).await;
    }
}

/// The error answer to one line of the client, if it is a request.
fn refusal(line: &str, why: &str) -> Option<String> {
    let msg: serde_json::Value = serde_json::from_str(line).ok()?;
    let id = msg.get("id")?.clone();
    msg.get("method")?;
    let answer = serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": -32000, "message": why }
    });
    Some(answer.to_string())
}

/// The client's handshake, kept to be replayed to a Pit Box that came back.
#[derive(Default)]
struct Handshake {
    initialize: Option<String>,
    initialized: Option<String>,
}

impl Handshake {
    fn note(&mut self, line: &str) {
        match method_of(line).as_deref() {
            Some("initialize") => self.initialize = Some(line.to_string()),
            Some("notifications/initialized") => self.initialized = Some(line.to_string()),
            _ => {}
        }
    }
}

fn parse(line: &str) -> Option<serde_json::Value> {
    serde_json::from_str(line).ok()
}

fn method_of(line: &str) -> Option<String> {
    parse(line)?.get("method")?.as_str().map(str::to_string)
}

/// Whether `line` answers the request `request`: its id, and no method.
fn answers(line: &str, request: &str) -> bool {
    let (Some(a), Some(r)) = (parse(line), parse(request)) else {
        return false;
    };
    a.get("method").is_none() && a.get("id").is_some() && a.get("id") == r.get("id")
}

/// One line out, flushed.
async fn send<W: tokio::io::AsyncWrite + Unpin>(out: &mut W, line: &str) -> io::Result<()> {
    out.write_all(format!("{line}\n").as_bytes()).await?;
    out.flush().await
}

type PipeLines = tokio::io::Lines<BufReader<tokio::io::ReadHalf<NamedPipeClient>>>;
type PipeWriter = tokio::io::WriteHalf<NamedPipeClient>;

/// Replays the handshake on a fresh pipe, its answer swallowed: the client
/// had its own from the first Pit Box.
async fn replay(lines: &mut PipeLines, to_pitbox: &mut PipeWriter, hs: &Handshake) -> io::Result<()> {
    if let Some(init) = &hs.initialize {
        send(to_pitbox, init).await?;
        let answered = tokio::time::timeout(START_WAIT, async {
            while let Some(line) = lines.next_line().await? {
                if answers(&line, init) {
                    return Ok(());
                }
            }
            Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Pit Box closed during the handshake",
            ))
        })
        .await;
        answered.map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "no answer to the handshake"))??;
    }
    if let Some(note) = &hs.initialized {
        send(to_pitbox, note).await?;
    }
    Ok(())
}

/// Relays until the client goes away, following Pit Box as it closes and
/// comes back. Lines from a pipe come through a task of their own, tagged
/// with the pipe's generation: one from a pipe since replaced is dropped.
async fn serve(name: String, pitbox: PathBuf) {
    let (from_pipes, mut pipe_lines) = tokio::sync::mpsc::unbounded_channel::<(u64, Option<String>)>();
    let mut stdin = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    let mut hs = Handshake::default();
    let mut to_pitbox: Option<PipeWriter> = None;
    let mut generation = 0u64;
    // Whether the session ever reached Pit Box: from then on, it is never
    // started by the bridge, only waited for.
    let mut reached = false;
    let mut why: &'static str = OFF;
    loop {
        tokio::select! {
            got = stdin.next_line() => {
                let Ok(Some(line)) = got else { return };
                if to_pitbox.is_none() {
                    match connect(&name, &pitbox, !reached).await {
                        Outcome::Relay(pipe) => {
                            let (from_pitbox, mut writer) = tokio::io::split(pipe);
                            let mut lines = BufReader::new(from_pitbox).lines();
                            match replay(&mut lines, &mut writer, &hs).await {
                                Ok(()) => {
                                    generation += 1;
                                    let (tx, g) = (from_pipes.clone(), generation);
                                    tokio::spawn(async move {
                                        while let Ok(Some(l)) = lines.next_line().await {
                                            if tx.send((g, Some(l))).is_err() {
                                                return;
                                            }
                                        }
                                        let _ = tx.send((g, None));
                                    });
                                    to_pitbox = Some(writer);
                                    // Back on a Pit Box after the client
                                    // initialized: its tools may be others.
                                    if reached && hs.initialize.is_some() && send(&mut stdout, LIST_CHANGED).await.is_err() {
                                        return;
                                    }
                                    reached = true;
                                }
                                Err(e) => {
                                    eprintln!("pitbox-mcp: the handshake was not replayed ({e})");
                                    why = CLOSED;
                                }
                            }
                        }
                        Outcome::Refuse(r) => why = r,
                    }
                }
                hs.note(&line);
                let sent = match to_pitbox.as_mut() {
                    Some(w) => send(w, &line).await.is_ok(),
                    None => false,
                };
                if !sent {
                    to_pitbox = None;
                    if let Some(answer) = refusal(&line, why) {
                        if send(&mut stdout, &answer).await.is_err() {
                            return;
                        }
                    }
                }
            }
            Some((g, got)) = pipe_lines.recv() => {
                if g != generation {
                    continue;
                }
                match got {
                    Some(line) => {
                        if send(&mut stdout, &line).await.is_err() {
                            return;
                        }
                    }
                    None => {
                        eprintln!("pitbox-mcp: Pit Box closed the pipe; waiting for it to come back");
                        to_pitbox = None;
                        why = CLOSED;
                    }
                }
            }
        }
    }
}

/// The Pit Box to talk to: `--pitbox <path>`, or the `pitbox.exe` beside the
/// bridge. Claude Desktop runs a copy of the bridge from its own folder, with
/// nothing beside it: the package passes the path (MCP§2).
fn pitbox_path(mut args: impl Iterator<Item = String>) -> io::Result<PathBuf> {
    while let Some(a) = args.next() {
        if a == "--pitbox" {
            return args
                .next()
                .map(PathBuf::from)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "--pitbox needs a path"));
        }
    }
    Ok(std::env::current_exe()?.with_file_name("pitbox.exe"))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let pitbox = match pitbox_path(std::env::args().skip(1)) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pitbox-mcp: cannot locate Pit Box ({e})");
            return ExitCode::FAILURE;
        }
    };
    let name = match winsec::pipe_name() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("pitbox-mcp: no pipe name ({e})");
            return ExitCode::FAILURE;
        }
    };
    serve(name, pitbox).await;
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MCP§3: a request gets an error with its own id, a notification gets
    /// nothing — the client is never left waiting, and never answered twice.
    #[test]
    fn a_refusal_answers_requests_only() {
        let answer = refusal(r#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#, OFF).expect("a request");
        let v: serde_json::Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(v["id"], 7, "its own id");
        assert_eq!(v["error"]["message"], OFF, "the reason, for the assistant to say");
        assert_eq!(
            refusal(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, OFF),
            None,
            "no answer to a notification"
        );
        assert_eq!(refusal("not json", OFF), None, "nor to noise");
    }

    /// MCP§3: the handshake kept is the client's own, and only an answer
    /// with the request's id is taken for the answer to it.
    #[test]
    fn the_handshake_is_kept_and_its_answer_recognised() {
        let init = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}"#;
        let mut hs = Handshake::default();
        hs.note(init);
        hs.note(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        hs.note(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
        assert_eq!(hs.initialize.as_deref(), Some(init), "the initialize request");
        assert!(hs.initialized.is_some(), "and its notification");
        assert!(answers(r#"{"jsonrpc":"2.0","id":0,"result":{}}"#, init), "same id");
        assert!(!answers(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, init), "another id");
        assert!(
            !answers(r#"{"jsonrpc":"2.0","id":0,"method":"ping"}"#, init),
            "a request of the server is no answer"
        );
    }

    /// MCP§2: the Pit Box named by the package wins over the one beside the
    /// bridge, which is the default.
    #[test]
    fn the_pitbox_path_comes_from_the_package_first() {
        let args = ["--pitbox", r"C:Pit Boxpitbox.exe"].map(String::from);
        assert_eq!(
            pitbox_path(args.into_iter()).unwrap(),
            PathBuf::from(r"C:Pit Boxpitbox.exe"),
            "named"
        );
        let beside = pitbox_path(std::iter::empty()).unwrap();
        assert_eq!(
            beside.file_name().unwrap(),
            "pitbox.exe",
            "beside the bridge by default"
        );
        assert!(
            pitbox_path(["--pitbox".to_string()].into_iter()).is_err(),
            "a flag without its path"
        );
    }

    /// MCP§7: the bridge's own executable is the same file whatever the case
    /// of its path.
    #[test]
    fn the_same_exe_ignores_case() {
        let me = std::env::current_exe().unwrap();
        let upper = PathBuf::from(me.to_string_lossy().to_uppercase());
        assert!(same_exe(&me, &upper), "case is no difference");
        assert!(!same_exe(&me, Path::new(r"C:\Windows\notepad.exe")), "another file");
    }
}
