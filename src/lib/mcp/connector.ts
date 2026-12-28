// The AI connector (docs/SPEC-mcp.md, MCP§): its state for the Settings tab,
// how each client is plugged in, and the event of a draft arrived.
import { invoke } from "@tauri-apps/api/core";

export interface ClientSeen {
  name: string;
  /** RFC 3339. */
  last_call: string;
}

export interface McpStatus {
  /** The switch, as `config.json` holds it. */
  enabled: boolean;
  /** Serving the pipe; switched on but not running: it could not start. */
  running: boolean;
  /** Since Pit Box started, the most recent first. */
  clients: ClientSeen[];
  /** `false`: the bridge is not beside Pit Box, no client can connect. */
  bridge_found: boolean;
  /** Bridges seen that are not the one Pit Box ships: a client's copy made
   * by an older Pit Box (MCP§3). */
  stale_bridges: string[];
  chatgpt_toml: string;
  gemini_json: string;
}

/** What `mcp://draft` carries: a draft the connector wrote (MCP§5). */
export interface DraftArrived {
  id: string;
  client: string;
}

/** Writes the switch and applies it at once (MCP§3). A write: no silent
 * fallback, the caller shows the error. */
export function setMcpEnabled(enabled: boolean): Promise<void> {
  return invoke<void>("mcp_set_enabled", { enabled });
}

export function mcpStatus(): Promise<McpStatus> {
  return invoke<McpStatus>("mcp_status");
}

/** Writes the `.mcpb` package and shows it in the Explorer, to be dragged
 * into Claude Desktop. */
export function installInClaude(): Promise<void> {
  return invoke<void>("mcp_install_claude");
}

/** Says which language the window is in: when Pit Box follows Windows, only
 * the webview knows, and the assistant asks before translating (MCP§9). */
export function reportLanguage(lang: string): void {
  invoke<void>("mcp_report_language", { lang }).catch((e) => console.error("report the language to the connector", e));
}

/** How many mods have a translated description. */
export function countDescriptionTranslations(): Promise<number> {
  return invoke<number>("count_description_translations");
}

/** Back to the mods' own descriptions, all of them. */
export function clearDescriptionTranslations(): Promise<void> {
  return invoke<void>("clear_description_translations");
}
