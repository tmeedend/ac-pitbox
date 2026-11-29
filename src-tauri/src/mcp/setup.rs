//! What it takes to plug an AI client into Pit Box (MCP§2): the `.mcpb`
//! package Claude Desktop installs with a double-click, and the lines the
//! ChatGPT desktop app and Gemini CLI take.
//!
//! Every client launches the bridge with `--pitbox <path>`: the Pit Box it
//! may talk to, and the only one it trusts at the other end of the pipe
//! (MCP§7). Claude Desktop copies a package's files into its own folder, so a
//! bridge there has no `pitbox.exe` beside it — the path is what tells it.

use std::io::Write;
use std::path::Path;

use serde_json::json;

/// The bridge's file name, beside `pitbox.exe` once installed.
pub const BRIDGE_EXE: &str = "pitbox-mcp.exe";

/// The arguments every client passes the bridge.
fn bridge_args(pitbox: &Path) -> Vec<String> {
    vec!["--pitbox".into(), pitbox.display().to_string()]
}

/// The package's manifest (MCPB `manifest.json`): a native server, the bridge
/// inside the package, Windows only.
pub fn mcpb_manifest(pitbox: &Path, version: &str) -> serde_json::Value {
    json!({
        "manifest_version": "0.3",
        "name": "pitbox",
        "display_name": "Pit Box",
        "version": version,
        "description": "Your Assetto Corsa library in Pit Box: championships proposed on what is installed, saved as drafts for you to review.",
        "author": { "name": "Pit Box" },
        "server": {
            "type": "binary",
            "entry_point": format!("server/{BRIDGE_EXE}"),
            "mcp_config": {
                "command": format!("${{__dirname}}/server/{BRIDGE_EXE}"),
                "args": bridge_args(pitbox),
            },
        },
        "compatibility": { "platforms": ["win32"] },
    })
}

/// Writes the `.mcpb` package to `dest`: the manifest and a copy of the
/// bridge. Written to a temporary name first, so a package cut short is
/// never the one opened.
pub fn write_mcpb(dest: &Path, bridge: &Path, pitbox: &Path, version: &str) -> std::io::Result<()> {
    let tmp = dest.with_extension("mcpb.tmp");
    {
        let file = std::fs::File::create(&tmp)?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("manifest.json", options)?;
        let manifest = serde_json::to_vec_pretty(&mcpb_manifest(pitbox, version))?;
        zip.write_all(&manifest)?;
        zip.start_file(format!("server/{BRIDGE_EXE}"), options)?;
        zip.write_all(&std::fs::read(bridge)?)?;
        zip.finish()?;
    }
    std::fs::rename(&tmp, dest)
}

/// What the ChatGPT desktop app's `config.toml` takes (`[mcp_servers.<name>]`),
/// in TOML literal strings: a Windows path keeps its backslashes as they are.
pub fn chatgpt_toml(bridge: &Path, pitbox: &Path) -> String {
    let args: Vec<String> = bridge_args(pitbox).iter().map(|a| toml_str(a)).collect();
    format!(
        "[mcp_servers.pitbox]\ncommand = {}\nargs = [{}]\n",
        toml_str(&bridge.display().to_string()),
        args.join(", ")
    )
}

/// A literal string when it can be one (no quote inside), a basic string
/// with its escapes otherwise.
fn toml_str(s: &str) -> String {
    if s.contains('\'') {
        format!("{s:?}")
    } else {
        format!("'{s}'")
    }
}

/// What Gemini CLI's `settings.json` takes under `mcpServers`. The server's
/// name has no underscore: Gemini CLI splits tool names on it.
pub fn gemini_json(bridge: &Path, pitbox: &Path) -> String {
    let v = json!({ "mcpServers": { "pitbox": {
        "command": bridge.display().to_string(),
        "args": bridge_args(pitbox),
    }}});
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// MCP§2: the package holds its manifest and the bridge, and the manifest
    /// launches the bridge inside the package with the path of this Pit Box.
    #[test]
    fn the_package_holds_the_bridge_and_names_this_pitbox() {
        let base = crate::testutil::temp_dir("mcpb");
        let bridge = base.join(BRIDGE_EXE);
        std::fs::write(&bridge, b"MZ fake bridge").unwrap();
        let pitbox = Path::new(r"C:\Program Files\Pit Box\pitbox.exe");
        let dest = base.join("pitbox.mcpb");
        write_mcpb(&dest, &bridge, pitbox, "0.12.0").unwrap();
        assert!(!dest.with_extension("mcpb.tmp").exists(), "no temporary left");
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&dest).unwrap()).unwrap();
        let mut exe = Vec::new();
        zip.by_name("server/pitbox-mcp.exe")
            .unwrap()
            .read_to_end(&mut exe)
            .unwrap();
        assert_eq!(exe, b"MZ fake bridge", "the bridge, byte for byte");
        let mut text = String::new();
        zip.by_name("manifest.json").unwrap().read_to_string(&mut text).unwrap();
        let m: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(m["server"]["type"], "binary", "a native server");
        assert_eq!(
            m["server"]["mcp_config"]["args"][1], r"C:\Program Files\Pit Box\pitbox.exe",
            "the Pit Box the bridge trusts"
        );
        assert_eq!(m["version"], "0.12.0", "the app's version");
    }

    /// MCP§2: a Windows path survives the TOML and the JSON untouched.
    #[test]
    fn the_client_lines_keep_windows_paths() {
        let bridge = Path::new(r"C:\Pit Box\pitbox-mcp.exe");
        let pitbox = Path::new(r"C:\Pit Box\pitbox.exe");
        let toml = chatgpt_toml(bridge, pitbox);
        assert!(
            toml.contains(r"command = 'C:\Pit Box\pitbox-mcp.exe'"),
            "a literal string: {toml}"
        );
        assert!(toml.contains(r"args = ['--pitbox', 'C:\Pit Box\pitbox.exe']"), "{toml}");
        let json: serde_json::Value = serde_json::from_str(&gemini_json(bridge, pitbox)).unwrap();
        assert_eq!(
            json["mcpServers"]["pitbox"]["command"], r"C:\Pit Box\pitbox-mcp.exe",
            "read back as written"
        );
    }
}
