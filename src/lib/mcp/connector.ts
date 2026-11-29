// The AI connector (docs/SPEC-mcp.md, MCP§): its state for the Settings tab,
// how each client is plugged in, and the event of a draft arrived.
import { invoke } from "@tauri-apps/api/core";

export interface ClientSeen {
  name: string;
  /** RFC 3339. */
  last_call: string;
}

export interface McpStatus {
  running: boolean;
  /** Since Pit Box started, the most recent first. */
  clients: ClientSeen[];
  /** `false`: the bridge is not beside Pit Box, no client can connect. */
  bridge_found: boolean;
  chatgpt_toml: string;
  gemini_json: string;
}

/** What `mcp://draft` carries: a draft the connector wrote (MCP§5). */
export interface DraftArrived {
  id: string;
  client: string;
}

export function mcpStatus(): Promise<McpStatus> {
  return invoke<McpStatus>("mcp_status");
}

/** Writes the `.mcpb` package and shows it in the Explorer, to be dragged
 * into Claude Desktop. */
export function installInClaude(): Promise<void> {
  return invoke<void>("mcp_install_claude");
}
