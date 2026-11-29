//! The name of the AI connector's pipe (MCP§3, MCP§7), and the few Windows
//! calls both of its ends need.
//!
//! Shared by the application (which creates the pipe, `server.rs`) and the
//! bridge `pitbox-mcp` (which opens it, `bin/pitbox-mcp.rs`): the bridge
//! includes this file by path rather than linking the application's library,
//! so it stays a small executable that knows nothing of Pit Box. Nothing here
//! may therefore use `crate::`, and nothing here may be used by one end only —
//! the other would warn of dead code.
//!
//! **A pipe is not private by default** — the trap that sets the rules
//! (mcp-research.md §4). Created without a security descriptor, a named pipe
//! gives read access to Everyone and to the anonymous account. Hence a name
//! that carries the user's SID (two sessions never meet), an access list for
//! that user only (`server.rs`), and a bridge that checks who serves the pipe
//! before relaying anything (`bin/pitbox-mcp.rs`).

use std::io;

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub fn os_err(e: windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(e.code().0 & 0xFFFF)
}

/// A handle closed when dropped.
pub struct Owned(pub HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle was opened by its owner and is closed once.
        if let Err(e) = unsafe { CloseHandle(self.0) } {
            log::warn!("mcp: a handle did not close ({e})");
        }
    }
}

/// The SID of the user this process runs as, `S-1-5-21-…`.
pub fn current_user_sid() -> io::Result<String> {
    // SAFETY: plain Win32 calls on buffers sized by the first call; the token
    // handle is closed by `Owned`, the string freed by `LocalFree`.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(os_err)?;
        let token = Owned(token);
        let mut size = 0u32;
        // The first call only measures: it fails by design, and says so.
        let _ = GetTokenInformation(token.0, TokenUser, None, 0, &mut size);
        let mut buf = vec![0u8; size as usize];
        GetTokenInformation(token.0, TokenUser, Some(buf.as_mut_ptr().cast()), size, &mut size).map_err(os_err)?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text).map_err(os_err)?;
        let sid = text
            .to_string()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        LocalFree(Some(HLOCAL(text.0.cast())));
        sid
    }
}

/// `\\.\pipe\pitbox-mcp-<SID>`.
pub fn pipe_name() -> io::Result<String> {
    Ok(format!(r"\\.\pipe\pitbox-mcp-{}", current_user_sid()?))
}
