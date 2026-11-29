//! `pitbox-mcp`: the bridge an AI client launches (docs/SPEC-mcp.md, MCP§3).
//!
//! Claude Desktop, the ChatGPT desktop app or Gemini CLI start this program
//! and speak MCP on its standard input and output. It knows nothing of the
//! protocol: it relays bytes to the named pipe that Pit Box serves, and Pit
//! Box answers. A bridge that never changes keeps working with every Pit Box
//! after it — and the installer may fail to replace it while a client keeps it
//! running (mcp-research.md §4).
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
use windows::core::PWSTR;
use windows::Win32::Foundation::{ERROR_PIPE_BUSY, HANDLE};
use windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, CREATE_BREAKAWAY_FROM_JOB, DETACHED_PROCESS, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

use winsec::{os_err, Owned};

/// How long a Pit Box just started gets to open its pipe: under the ten
/// seconds of the ChatGPT desktop app (`startup_timeout_sec`).
const START_WAIT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(100);

/// Why the bridge cannot relay: said to the assistant on every request.
const OFF: &str = "Pit Box's AI connector is turned off, or Pit Box could not be started. \
Ask the user to turn it on in Pit Box (Settings > AI connector).";
const NOT_PITBOX: &str = "The pipe this bridge opened is not served by Pit Box; nothing was sent.";
const BUSY: &str = "Pit Box did not accept the connection in time.";

/// The executable of the process serving the pipe this handle is a client of.
fn server_image(pipe: HANDLE) -> io::Result<PathBuf> {
    // SAFETY: `pipe` is a live client handle; the process handle is closed by
    // `Owned`; the buffer is sized and its length returned by the call.
    unsafe {
        let mut pid = 0u32;
        GetNamedPipeServerProcessId(pipe, &mut pid).map_err(os_err)?;
        let process = Owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(os_err)?);
        let mut buf = vec![0u16; 32_768];
        let mut len = buf.len() as u32;
        QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map_err(os_err)?;
        Ok(PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
    }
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
async fn connect(name: &str, pitbox: &Path) -> Outcome {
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
                Some(d) if Instant::now() >= d => return Outcome::Refuse(OFF),
                Some(_) => {}
                // A Pit Box that runs without a pipe has its connector off:
                // starting a second one would not change that.
                None if running(pitbox) => return Outcome::Refuse(OFF),
                None => {
                    launch(pitbox);
                    deadline = Some(Instant::now() + START_WAIT);
                }
            },
        }
        tokio::time::sleep(POLL).await;
    }
}

async fn relay(pipe: NamedPipeClient) {
    let (mut from_pitbox, mut to_pitbox) = tokio::io::split(pipe);
    let mut stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    tokio::select! {
        r = tokio::io::copy(&mut stdin, &mut to_pitbox) => {
            if let Err(e) = r { eprintln!("pitbox-mcp: input relay ended ({e})"); }
        }
        r = tokio::io::copy(&mut from_pitbox, &mut stdout) => {
            if let Err(e) = r { eprintln!("pitbox-mcp: output relay ended ({e})"); }
        }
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

async fn refuse_all(why: &'static str) {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(answer) = refusal(&line, why) {
            if stdout.write_all(format!("{answer}\n").as_bytes()).await.is_err() || stdout.flush().await.is_err() {
                return;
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
    match connect(&name, &pitbox).await {
        Outcome::Relay(pipe) => relay(pipe).await,
        Outcome::Refuse(why) => refuse_all(why).await,
    }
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
