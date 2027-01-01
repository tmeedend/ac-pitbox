//! The MCP server inside Pit Box (MCP§3): the protocol on the named pipe,
//! the tools of `tools`, the rate limit of the writes.
//!
//! **The protocol lives here, not in the bridge.** The bridge only relays
//! bytes between the assistant's application and this pipe: an old bridge
//! keeps working with a newer Pit Box — which matters, since the installer
//! may fail to replace a bridge an AI client keeps running
//! (mcp-research.md §4, tauri#15134).
//!
//! The application's state is reached through [`Provider`], which the
//! façade implements: this module stays free of Tauri, whose import alone
//! makes the library's test binary unrunnable (CLAUDE.md).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, GetPromptRequestParams, GetPromptResponse, Implementation,
    InitializeResult, ListPromptsResult, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
    Tool, ToolAnnotations,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ErrorData as McpError, ServerHandler};
use serde_json::{json, Value};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
pub use tokio_util::sync::CancellationToken;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};

use super::prompts;
use super::tools::{self, ToolSpec};
use super::winsec::{current_user_sid, os_err, process_image};
use super::ToolError;
use crate::championship::OFFERED;

/// What the server needs of the application: one tool run against its state.
pub trait Provider: Send + Sync + 'static {
    /// Runs the tool on a blocking thread's time: it locks the base and reads
    /// mod folders.
    fn call(&self, client: &str, tool: &str, args: &Value) -> Result<Value, ToolError>;

    /// A bridge connected, from this executable (MCP§3): the Settings tab
    /// says when it is not the one Pit Box ships. On a blocking thread's
    /// time: it may read both files.
    fn bridge_connected(&self, _bridge: &std::path::Path) {}
}

/// MCP§5: at most this many writes in a minute, whoever asks. A model that
/// loops does not fill the base; a person asking for drafts never notices.
pub const WRITES_PER_MINUTE: usize = 10;

/// The times of the last writes, within the window.
#[derive(Default)]
pub struct Limiter(VecDeque<Instant>);

impl Limiter {
    /// Records a write at `now` if the window allows one more.
    pub fn allow(&mut self, now: Instant) -> bool {
        while self
            .0
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(60))
        {
            self.0.pop_front();
        }
        if self.0.len() >= WRITES_PER_MINUTE {
            return false;
        }
        self.0.push_back(now);
        true
    }
}

#[derive(Clone)]
pub struct PitBoxServer {
    provider: Arc<dyn Provider>,
    limiter: Arc<Mutex<Limiter>>,
}

impl PitBoxServer {
    pub fn new(provider: Arc<dyn Provider>) -> Self {
        Self {
            provider,
            limiter: Arc::new(Mutex::new(Limiter::default())),
        }
    }
}

/// What the assistant is told of Pit Box, in a build with or without the
/// championships (MCP§3).
fn instructions(championships: bool) -> String {
    let head = if championships {
        WITH_CHAMPIONSHIPS
    } else {
        WITHOUT_CHAMPIONSHIPS
    };
    format!("{head}\n\n{TRANSLATING}")
}

const WITHOUT_CHAMPIONSHIPS: &str = "Pit Box is the user's Assetto Corsa mod manager. \
Read what is installed with the search and list tools, then propose a session, a grid of \
opponents or a weather plan with the create tools: each is saved beside the user's own, \
and the user starts it in Pit Box. Only reference ids the tools returned; an id Pit Box \
does not know comes back with the nearest ones it has in `closest`.\n\n\
Propose straight away, choosing the session type, length, AI strength, field, weather and \
start time yourself, and ask only when the request is truly ambiguous (no track and no car \
to go on, say). Pit Box reads nothing from the web: a real entry list comes from you. Every \
answer of the writing tools lists in `defaulted` what the proposal left to Pit Box's \
defaults: tell the user which of these you did not choose. Pit Box also checks what you \
cannot know, such as a track without an AI line: repeat to the user every warning a tool \
returns, in plain words, never leave one out.\n\n\
To tidy how the library is classified, read get_taxonomy and list_unresolved, then file the \
corrections with propose_classification: the user accepts or ignores them line by line.";

const WITH_CHAMPIONSHIPS: &str = "Pit Box is the user's Assetto Corsa mod manager. \
Read what is installed with the search and list tools, then propose a championship \
with create_championship_draft. It is saved as a draft that the user reviews and \
starts in Pit Box; validate_championship checks a proposal without saving it. \
Only reference ids the tools returned; an id Pit Box does not know comes back with the \
nearest ones it has in `closest`.\n\n\
A championship is worth a question first: before drafting one, ask the user, in one \
short message, what their request leaves open and would change the season: race length \
(the real distance, or a fraction of it), weather (the real weather of each round's date, \
or a chosen one), liveries, AI strength, damage, fuel consumption and tyre wear. Skip what \
they already said; when they tell you to choose, choose. A single session, a saved grid \
or a weather plan is not: propose it straight away, choosing the session type, length, AI \
strength, field, weather and start time yourself, and ask only when the request is truly \
ambiguous (no track and no car to go on, say). A race shortened by a factor k keeps its \
pit strategy with time_multiplier k and wear_follows_time true. Pit Box reads nothing \
from the web: a calendar or entry list comes from you. A real season's ruleset does not: \
Pit Box ships one per season (list_rulesets with its year): name it, set discipline, and \
set apply_recommended unless the user wants otherwise, saying which recommended settings \
you change and why. Make a ruleset by hand only when none matches, and say so. Answer \
questions about a season's rules from its ruleset, not from memory. Every answer of the writing tools lists in `defaulted` what the \
proposal left to Pit Box's defaults: tell the user which of these you did not choose. \
Pit Box also checks what you cannot know, such as a track without an AI line: repeat to \
the user every warning a tool returns, in plain words, never leave one out. The \
championship tools return a `summary` of the season: say it to the user in one sentence \
(rounds, playing time — a floor when `play_minutes_complete` is false —, rounds at night, \
in the wet, or whose weather is only known later); add nothing it does not say.";

const TRANSLATING: &str = "To translate the mods' descriptions, call get_display_language, tell the user which \
language Pit Box is in (and that it follows Windows, when it does) and wait for them to \
confirm the target, which can be any language. If they choose another one of the interface, \
say that those translations only show once Pit Box is in that language (English also stands \
in for a missing one); if Pit Box does not speak it, that they pick it under the description \
on a mod's page, once for the whole library. When they only want certain mods, search for \
their ids first and list only those. Then go batch after batch until none remains. Never \
replace an existing translation unless the user explicitly asks for it.";

fn to_tool(t: ToolSpec) -> Tool {
    let schema = match t.schema {
        Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    Tool::new(t.name, t.description, Arc::new(schema))
        .with_title(t.title)
        .annotate(
            ToolAnnotations::with_title(t.title)
                .read_only(t.read_only)
                .destructive(false)
                .idempotent(t.read_only)
                // Closed world: only the user's library, no request leaves.
                .open_world(false),
        )
}

/// A result's structured content must be an object (MCP): a list goes under
/// `items`.
fn as_object(v: Value) -> Value {
    if v.is_object() {
        v
    } else {
        json!({ "items": v })
    }
}

/// The name the assistant's application gave, from the handshake or the
/// request's metadata (protocol 2026-07-28 has no handshake).
fn client_name(context: &RequestContext<RoleServer>) -> String {
    context
        .peer
        .peer_info()
        .map(|p| p.client_info.name.clone())
        .or_else(|| context.meta.client_info().map(|c| c.name))
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "AI assistant".into())
}

impl ServerHandler for PitBoxServer {
    fn get_info(&self) -> ServerConfig {
        // `listChanged`: the bridge tells the client when a Pit Box that came
        // back may serve other tools (MCP§3), and the client must know to
        // listen for it.
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_tool_list_changed()
            .enable_prompts()
            .build();
        let mut info = InitializeResult::new(capabilities).with_instructions(instructions(OFFERED));
        info.server_info = Implementation::new("pitbox", env!("CARGO_PKG_VERSION")).with_title("Pit Box");
        info
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(
            tools::offered(OFFERED).into_iter().map(to_tool).collect(),
        ))
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        Ok(ListPromptsResult::with_all_items(prompts::list(OFFERED)))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, McpError> {
        prompts::get(&request.name, request.arguments.as_ref(), OFFERED)
            .map(Into::into)
            .ok_or_else(|| McpError::invalid_params("unknown prompt", None))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let name = request.name.to_string();
        let args = Value::Object(request.arguments.unwrap_or_default());
        // Not listed, so not callable by a client that remembers its name.
        if !tools::is_offered(&name, OFFERED) {
            let err = ToolError::about("UnknownTool", name);
            return Ok(CallToolResult::structured_error(json!(err)).into());
        }
        let client = client_name(&context);
        let allowed = || {
            // A panic elsewhere must not refuse every write until a restart.
            let mut limiter = self.limiter.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            limiter.allow(Instant::now())
        };
        if tools::writes(&name) && !allowed() {
            let err = ToolError::about("TooManyWrites", WRITES_PER_MINUTE.to_string());
            return Ok(CallToolResult::structured_error(json!(err)).into());
        }
        let provider = self.provider.clone();
        let run = tokio::task::spawn_blocking(move || provider.call(&client, &name, &args)).await;
        let result = match run {
            Ok(Ok(v)) => CallToolResult::structured(as_object(v)),
            Ok(Err(e)) => CallToolResult::structured_error(json!(e)),
            Err(e) => CallToolResult::structured_error(json!(ToolError::internal(e))),
        };
        Ok(result.into())
    }
}

/// Security attributes that let the current user, and nobody else, open the
/// pipe (MCP§7). Kept alive as long as the pipe is served: every instance of
/// the pipe is created with them.
pub struct OwnerOnly {
    descriptor: PSECURITY_DESCRIPTOR,
    attrs: SECURITY_ATTRIBUTES,
}

// SAFETY: the descriptor is immutable once built and freed only on drop; the
// raw pointers are never written through.
unsafe impl Send for OwnerOnly {}
unsafe impl Sync for OwnerOnly {}

impl OwnerOnly {
    pub fn new() -> std::io::Result<Box<Self>> {
        // `P`: protected, nothing inherited. One entry: all access to the
        // user's SID — not `OW` (owner rights), which follows an elevated
        // owner the app never has, and reads less plainly.
        let sddl = format!("D:P(A;;GA;;;{})", current_user_sid()?);
        let wide: Vec<u16> = sddl.encode_utf16().chain(Some(0)).collect();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `wide` is NUL-terminated and outlives the call.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(wide.as_ptr()),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
            .map_err(os_err)?;
        }
        // Boxed, so the attributes keep their address once handed out.
        let mut out = Box::new(Self {
            descriptor,
            attrs: SECURITY_ATTRIBUTES::default(),
        });
        out.attrs = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: out.descriptor.0,
            bInheritHandle: false.into(),
        };
        Ok(out)
    }

    /// What `create_with_security_attributes_raw` takes.
    pub fn as_ptr(&self) -> *mut std::ffi::c_void {
        &self.attrs as *const SECURITY_ATTRIBUTES as *mut std::ffi::c_void
    }
}

impl Drop for OwnerOnly {
    fn drop(&mut self) {
        // SAFETY: allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
        unsafe {
            LocalFree(Some(HLOCAL(self.descriptor.0)));
        }
    }
}

/// The executable at the other end of a connected pipe: the bridge.
fn client_image(pipe: &NamedPipeServer) -> std::io::Result<std::path::PathBuf> {
    use std::os::windows::io::AsRawHandle;
    let mut pid = 0u32;
    // SAFETY: `pipe` is a live, connected server handle.
    unsafe {
        windows::Win32::System::Pipes::GetNamedPipeClientProcessId(
            windows::Win32::Foundation::HANDLE(pipe.as_raw_handle()),
            &mut pid,
        )
    }
    .map_err(os_err)?;
    process_image(pid)
}

/// Serves the connector on `name` until `stop` is cancelled: one MCP session
/// per connection, every instance of the pipe for the current user only.
/// Cancelling ends the sessions in progress too — switching the connector
/// off cuts an assistant off at once, not at its next connection.
///
/// The first instance is created as such: if another program already holds
/// the name, this fails rather than share it (MCP§7).
pub async fn listen(name: String, provider: Arc<dyn Provider>, stop: CancellationToken) -> std::io::Result<()> {
    let security = OwnerOnly::new()?;
    let create = |first: bool| -> std::io::Result<NamedPipeServer> {
        let mut options = ServerOptions::new();
        options.first_pipe_instance(first).reject_remote_clients(true);
        // SAFETY: `security` outlives every instance created here: it is
        // owned by this future, which runs as long as the pipe is served.
        unsafe { options.create_with_security_attributes_raw(&name, security.as_ptr()) }
    };
    let mut pipe = create(true)?;
    let server = PitBoxServer::new(provider.clone());
    loop {
        let connected = tokio::select! {
            r = pipe.connect() => r,
            _ = stop.cancelled() => return Ok(()),
        };
        if let Err(e) = connected {
            // A client gone before the connection completed: that instance
            // is spent, the connector is not — it serves the next one.
            log::warn!("mcp: a connection failed ({e})");
            pipe = create(false)?;
            continue;
        }
        // A new instance before serving this one: the next client never finds
        // the name gone.
        let connected = std::mem::replace(&mut pipe, create(false)?);
        match client_image(&connected) {
            Ok(bridge) => {
                let provider = provider.clone();
                tokio::task::spawn_blocking(move || provider.bridge_connected(&bridge));
            }
            Err(e) => log::warn!("mcp: the bridge's executable is unknown ({e})"),
        }
        let server = server.clone();
        let session_stop = stop.child_token();
        tokio::spawn(async move {
            match rmcp::service::serve_server_with_ct(server, connected, session_stop).await {
                Ok(running) => {
                    if let Err(e) = running.waiting().await {
                        log::warn!("mcp: a session ended on an error ({e})");
                    }
                }
                Err(e) => log::warn!("mcp: a session did not start ({e})"),
            }
        });
    }
}

#[cfg(test)]
mod tests;
