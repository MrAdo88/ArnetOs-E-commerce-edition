// Zelfde lijst als de kern (crates/arnet-core/src/mcp_clients.rs, B120), voor de demo-backend.
// Wie de kern verandert, past dit mee aan.
import type { McpClient } from "./types";

function tomlString(s: string): string {
  return JSON.stringify(s); // gelijk aan TOML-basisstring voor gewone paden (backslash en aanhalingsteken ge-escaped)
}

export function mcpClientConfigs(exe: string): McpClient[] {
  const servers = JSON.stringify({ mcpServers: { arnet: { command: exe, args: ["--mcp"] } } }, null, 2);
  const text: Record<string, string> = {
    servers,
    claude: `claude mcp add --scope user arnet -- "${exe.replace(/"/g, "")}" --mcp`,
    vscode: JSON.stringify({ servers: { arnet: { type: "stdio", command: exe, args: ["--mcp"] } } }, null, 2),
    toml: `[mcp_servers.arnet]\ncommand = ${tomlString(exe)}\nargs = ["--mcp"]\n`,
  };
  return [
    { id: "claude-app", name: "Claude-app (Windows en Mac)", kind: "json", place: "claude_desktop_config.json", steps: ["Open de Claude-app → Instellingen → Ontwikkelaar → Configuratie bewerken.", "Plak de tekst hieronder in dat bestand (staat er al iets, voeg dan alleen het onderdeel \"arnet\" toe bij mcpServers).", "Sla op en start de Claude-app opnieuw."], text: text.servers },
    { id: "claude-code", name: "Claude Code (terminal)", kind: "opdracht", place: "Terminal of PowerShell", steps: ["Open een terminal (Mac/Linux) of PowerShell (Windows).", "Plak de regel hieronder en druk op Enter.", "Typ in Claude Code /mcp om te zien dat \"arnet\" verbonden is."], text: text.claude },
    { id: "cursor", name: "Cursor", kind: "json", place: "mcp.json in de map .cursor in je gebruikersmap", steps: ["Open Cursor → Instellingen → MCP → nieuwe MCP-server toevoegen (opent mcp.json).", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op; Cursor laat een groene stip zien als het werkt."], text: text.servers },
    { id: "vscode", name: "VS Code (GitHub Copilot)", kind: "json", place: "mcp.json (gebruikersinstellingen van VS Code)", steps: ["Open VS Code → Opdrachtenpalet (Ctrl/Cmd+Shift+P) → \"MCP: Open User Configuration\".", "Plak de tekst hieronder (of voeg \"arnet\" toe bij servers).", "Sla op en kies in de Copilot-chat de modus Agent."], text: text.vscode },
    { id: "windsurf", name: "Windsurf", kind: "json", place: "mcp_config.json (map .codeium/windsurf in je gebruikersmap)", steps: ["Open Windsurf → Instellingen → Cascade → MCP-servers → \"Bekijk ruwe configuratie\".", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op en vernieuw de MCP-servers."], text: text.servers },
    { id: "codex", name: "OpenAI Codex (terminal en app)", kind: "toml", place: "config.toml in de map .codex in je gebruikersmap", steps: ["Open het bestand config.toml in de map .codex in je gebruikersmap (maak het aan als het er niet is).", "Plak de tekst hieronder onderaan het bestand.", "Start Codex opnieuw; met /mcp zie je \"arnet\"."], text: text.toml },
    { id: "gemini-cli", name: "Gemini CLI", kind: "json", place: "settings.json in de map .gemini in je gebruikersmap", steps: ["Open settings.json in de map .gemini in je gebruikersmap (maak het aan als het er niet is).", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Start Gemini CLI opnieuw; met /mcp zie je \"arnet\"."], text: text.servers },
    { id: "lm-studio", name: "LM Studio (lokale modellen)", kind: "json", place: "mcp.json van LM Studio", steps: ["Open LM Studio → tabblad Program → Install → Edit mcp.json.", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op; kies in een gesprek een model dat gereedschap kan gebruiken."], text: text.servers },
  ];
}

/** Zelfde gereedschap per recht als de kern (mcp::tools), voor de demo-zelftest. */
export const MCP_TOOLS_BY_SCOPE: Record<string, string[]> = {
  lezen: ["arnet_list_agents", "arnet_get_tasks", "arnet_list_workflows", "arnet_get_workflow", "arnet_get_agent_capabilities", "arnet_get_sales", "arnet_get_approvals", "arnet_get_activity", "arnet_search_knowledge", "arnet_get_agenda", "arnet_get_mail", "arnet_list_quick_tasks", "arnet_team_status"],
  taken: ["arnet_assign_task", "arnet_get_task_status", "arnet_run_quick_task", "arnet_wait_for_task", "arnet_list_my_tasks", "arnet_cancel_task"],
  voorstellen: ["arnet_propose_mail", "arnet_propose_webhook"],
  bestanden: ["arnet_files_folders", "arnet_files_list", "arnet_files_read", "arnet_files_search"],
  altijd: ["arnet_emergency_stop"],
};
