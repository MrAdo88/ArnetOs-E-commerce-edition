import { loadConfig } from "./config.js";
import { startServer } from "./server.js";

async function main(): Promise<void> {
  const config = loadConfig();

  if (!config.adminPassword) {
    console.warn(
      "[arnet-mcp] WAARSCHUWING: ARNETOS_ADMIN_PASSWORD is niet ingesteld in .env. OAuth-goedkeuringen via /oauth/authorize worden geblokkeerd totdat dit is ingevuld."
    );
  }
  if (!process.env.JWT_SECRET) {
    console.warn(
      "[arnet-mcp] WAARSCHUWING: JWT_SECRET is niet ingesteld in .env; een tijdelijke sleutel wordt gebruikt (tokens overleven herstart niet)."
    );
  }

  const running = await startServer(config);
  console.log(`[arnet-mcp] Luistert op ${running.baseUrl}`);
  console.log(`[arnet-mcp] MCP endpoint:   ${config.publicBaseUrl}/mcp`);
  console.log(`[arnet-mcp] Health check:   ${running.baseUrl}/health`);
  console.log(`[arnet-mcp] OAuth metadata: ${config.publicBaseUrl}/.well-known/oauth-authorization-server`);
  console.log(`[arnet-mcp] ArnetOS data:   ${config.arnetDataDir}`);

  const shutdown = async (signal: string) => {
    console.log(`\n[arnet-mcp] ${signal} ontvangen, netjes afsluiten...`);
    await running.close();
    process.exit(0);
  };

  process.on("SIGINT", () => void shutdown("SIGINT"));
  process.on("SIGTERM", () => void shutdown("SIGTERM"));
}

main().catch((err) => {
  console.error("[arnet-mcp] Starten mislukt:", err instanceof Error ? err.message : String(err));
  process.exit(1);
});
