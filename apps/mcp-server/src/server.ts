import crypto from "node:crypto";
import type http from "node:http";
import type { AddressInfo } from "node:net";
import express, { type NextFunction, type Request, type Response } from "express";
import type { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StreamableHTTPServerTransport } from "@modelcontextprotocol/sdk/server/streamableHttp.js";
import { isInitializeRequest } from "@modelcontextprotocol/sdk/types.js";
import { ArnetBridge } from "./arnet-bridge.js";
import type { ServerConfig } from "./config.js";
import { OAuthService, type AuthContext } from "./oauth.js";
import { OAuthStore } from "./oauth-store.js";
import { createArnetMcpServer } from "./tools.js";

interface ActiveSession {
  transport: StreamableHTTPServerTransport;
  server: McpServer;
  auth: AuthContext;
  lastUsedAt: number;
}

export interface RunningMcpServer {
  app: express.Express;
  httpServer: http.Server;
  port: number;
  baseUrl: string;
  close: () => Promise<void>;
}

function isInitPayload(body: unknown): boolean {
  if (isInitializeRequest(body)) return true;
  if (Array.isArray(body)) {
    return body.some((item) => isInitializeRequest(item));
  }
  return false;
}

export function createApp(config: ServerConfig): {
  app: express.Express;
  cleanup: () => Promise<void>;
} {
  const app = express();
  app.set("trust proxy", 1);
  app.disable("x-powered-by");

  const startedAt = Date.now();
  const bridge = new ArnetBridge(config);
  const oauthStore = new OAuthStore(config.oauthDbPath);
  const oauth = new OAuthService(config, oauthStore, (actor, action, detail) => {
    bridge.appendLog(actor, action, detail);
  });

  const sessions = new Map<string, ActiveSession>();

  const idleTimer = setInterval(() => {
    const cutoff = Date.now() - config.sessionIdleTtlMs;
    for (const [id, entry] of sessions.entries()) {
      if (entry.lastUsedAt < cutoff) {
        sessions.delete(id);
        void entry.transport.close().catch(() => {});
        void entry.server.close().catch(() => {});
      }
    }
  }, 5 * 60_000);
  idleTimer.unref();

  // Minimal request logging (method + path + status; never logs tokens, passwords or query secrets)
  app.use((req: Request, res: Response, next: NextFunction) => {
    const start = Date.now();
    res.on("finish", () => {
      console.log(`[arnet-mcp] ${req.method} ${req.path} -> ${res.statusCode} (${Date.now() - start}ms)`);
    });
    next();
  });

  // CORS middleware (must run before auth so preflight & 401 headers are readable by browser/cloud clients)
  app.use((req: Request, res: Response, next: NextFunction) => {
    const origin = req.header("origin");
    res.setHeader("Access-Control-Allow-Origin", origin || "*");
    res.setHeader("Vary", "Origin");
    res.setHeader("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS");
    res.setHeader(
      "Access-Control-Allow-Headers",
      "Authorization, Content-Type, Accept, Mcp-Session-Id, MCP-Protocol-Version"
    );
    res.setHeader(
      "Access-Control-Expose-Headers",
      "Mcp-Session-Id, MCP-Protocol-Version, WWW-Authenticate"
    );
    res.setHeader("Access-Control-Max-Age", "86400");

    if (req.method === "OPTIONS") {
      res.status(204).end();
      return;
    }
    next();
  });

  // Friendly root landing page so opening the base HTTPS URL in a browser confirms the server is live
  app.get("/", (_req: Request, res: Response) => {
    const dbStatus = bridge.checkDatabaseAvailable();
    const mcpUrl = `${config.publicBaseUrl}/mcp`;
    res
      .status(200)
      .setHeader("Content-Type", "text/html; charset=utf-8")
      .setHeader("Cache-Control", "no-store")
      .send(`<!doctype html>
<html lang="nl">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>ArnetOS Remote MCP</title>
  <style>
    body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;padding:20px;font-family:system-ui,sans-serif;background:#090d1c;color:#e5edff}
    main{max-width:520px;background:#0f172a;border:1px solid #334155;border-radius:16px;padding:28px}
    h1{margin:0 0 8px;font-size:22px}
    p{color:#cbd5e1;line-height:1.5}
    code{background:#1e293b;padding:3px 7px;border-radius:6px;word-break:break-all}
    .ok{color:#4ade80;font-weight:600}
    a{color:#60a5fa}
  </style>
</head>
<body>
  <main>
    <h1>ArnetOS Remote MCP-server</h1>
    <p class="ok">Status: Online (ArnetOS database: ${dbStatus.available ? "verbonden" : "niet gevonden"})</p>
    <p>Gebruik deze URL in <strong>Gemini</strong>, <strong>Claude</strong> of <strong>ChatGPT</strong> (Custom Connector / Remote MCP):</p>
    <p><code>${mcpUrl}</code></p>
    <p><a href="/health">/health</a> &middot; <a href="/.well-known/oauth-authorization-server">OAuth metadata</a> &middot; <a href="/.well-known/oauth-protected-resource">Resource metadata</a></p>
  </main>
</body>
</html>`);
  });

  // Health endpoint
  app.get("/health", (_req: Request, res: Response) => {
    const dbStatus = bridge.checkDatabaseAvailable();
    const emergency = bridge.getEmergencyStop();
    res.setHeader("Cache-Control", "no-store");
    res.status(200).json({
      ok: true,
      service: "arnetos-remote-mcp",
      version: "1.0.0",
      uptime_seconds: Math.floor((Date.now() - startedAt) / 1000),
      public_base_url: config.publicBaseUrl,
      arnet_db_available: dbStatus.available,
      emergency_stop_active: emergency.active,
      active_sessions: sessions.size,
      oauth_static_client_configured: Boolean(config.oauthClientId && config.oauthClientSecret),
      dev_bearer_configured: Boolean(config.devBearerToken),
    });
  });

  // OAuth 2.1 + PKCE + DCR + Discovery routes
  app.use(oauth.createRouter());

  // WhatsApp Business Cloud API webhook proxy -> lokale ArnetOS Rust-kern (/webhooks/whatsapp)
  // Behoudt de exacte ruwe JSON-bytes en X-Hub-Signature-256 header zodat HMAC-validatie
  // en ARIA's volledige tweerichtingspijplijn in één gedeeld brein (arnet-core) blijven draaien.
  const proxyWhatsAppWebhook = async (req: Request, res: Response): Promise<void> => {
    const queryIndex = req.originalUrl.indexOf("?");
    const querySuffix = queryIndex >= 0 ? req.originalUrl.slice(queryIndex) : "";
    const targetUrl = `${config.arnetCoreHttpUrl}/webhooks/whatsapp${querySuffix}`;
    const headers: Record<string, string> = {};
    const sig = req.header("x-hub-signature-256");
    if (sig) headers["X-Hub-Signature-256"] = sig;
    if (req.method === "POST") {
      headers["Content-Type"] = "application/json";
    }
    const rawBody = req.method === "POST" ? (Buffer.isBuffer(req.body) ? req.body : Buffer.from("")) : undefined;
    try {
      const upstream = await fetch(targetUrl, {
        method: req.method,
        headers,
        body: rawBody ? new Uint8Array(rawBody) : undefined,
        signal: AbortSignal.timeout(8_000),
      });
      const text = await upstream.text();
      const ct = upstream.headers.get("content-type") || "application/json; charset=utf-8";
      res.status(upstream.status).setHeader("Content-Type", ct).setHeader("Cache-Control", "no-store").send(text);
    } catch {
      res.status(502).json({
        error: "arnet_core_unreachable",
        error_description:
          "ArnetOS WhatsApp-webhook op ARNET_CORE_HTTP_URL is niet bereikbaar. Start ArnetOS Desktop of arnet-agentd --whatsapp-webhook 8765.",
      });
    }
  };

  app.get("/webhooks/whatsapp", (req: Request, res: Response) => {
    void proxyWhatsAppWebhook(req, res);
  });
  app.post(
    "/webhooks/whatsapp",
    express.raw({ type: "application/json", limit: "2mb" }),
    (req: Request, res: Response) => {
      void proxyWhatsAppWebhook(req, res);
    }
  );

  // Auth middleware for /mcp
  const requireMcpAuth = (req: Request, res: Response, next: NextFunction): void => {
    const auth = oauth.authenticateBearer(req.header("authorization"));
    if (!auth) {
      res
        .status(401)
        .setHeader("WWW-Authenticate", oauth.getWwwAuthenticateHeader())
        .setHeader("Cache-Control", "no-store")
        .json({
          error: "unauthorized",
          error_description: "Geldige Bearer-authenticatie vereist voor /mcp",
        });
      return;
    }
    (req as Request & { mcpAuth?: AuthContext }).mcpAuth = auth;
    next();
  };

  // POST /mcp — Streamable HTTP (stateful with Mcp-Session-Id + stateless & post-restart recovery)
  app.post(
    "/mcp",
    requireMcpAuth,
    express.json({ limit: "1mb" }),
    async (req: Request, res: Response) => {
      const auth = (req as Request & { mcpAuth: AuthContext }).mcpAuth;
      const incomingSessionId = req.header("mcp-session-id")?.trim();

      // Normalize Accept header for broader client compatibility while honoring Streamable HTTP spec
      const accept = req.headers.accept || "";
      if (!accept.includes("application/json") || !accept.includes("text/event-stream")) {
        req.headers.accept = "application/json, text/event-stream";
      }

      try {
        // 1. Existing active session
        if (incomingSessionId && sessions.has(incomingSessionId)) {
          const entry = sessions.get(incomingSessionId)!;
          entry.lastUsedAt = Date.now();
          entry.auth = auth;
          await entry.transport.handleRequest(req, res, req.body);
          return;
        }

        // 2. Initialize request -> start a new tracked session with Mcp-Session-Id
        if (isInitPayload(req.body)) {
          // Strip any stale Mcp-Session-Id so the SDK creates a clean new session
          delete req.headers["mcp-session-id"];

          let entryRef: ActiveSession | null = null;
          const server = createArnetMcpServer(bridge, () => entryRef?.auth ?? auth);
          const transport = new StreamableHTTPServerTransport({
            sessionIdGenerator: () => crypto.randomUUID(),
            enableJsonResponse: true,
            onsessioninitialized: (sessionId) => {
              if (entryRef) {
                sessions.set(sessionId, entryRef);
              }
            },
            onsessionclosed: (sessionId) => {
              sessions.delete(sessionId);
            },
          });

          entryRef = {
            transport,
            server,
            auth,
            lastUsedAt: Date.now(),
          };

          transport.onclose = () => {
            if (transport.sessionId) {
              sessions.delete(transport.sessionId);
            }
          };

          await server.connect(transport);
          await transport.handleRequest(req, res, req.body);
          return;
        }

        // 3. Stateless request OR stale/unknown Mcp-Session-Id (e.g. after server restart)
        // Seamlessly serve via ephemeral stateless transport so cloud clients never deadlock.
        delete req.headers["mcp-session-id"];
        const statelessServer = createArnetMcpServer(bridge, () => auth);
        const statelessTransport = new StreamableHTTPServerTransport({
          sessionIdGenerator: undefined,
          enableJsonResponse: true,
        });

        await statelessServer.connect(statelessTransport);
        res.on("close", () => {
          void statelessTransport.close().catch(() => {});
          void statelessServer.close().catch(() => {});
        });
        await statelessTransport.handleRequest(req, res, req.body);
      } catch {
        if (!res.headersSent) {
          res.status(500).json({
            jsonrpc: "2.0",
            error: {
              code: -32603,
              message: "Interne serverfout bij het verwerken van het MCP-verzoek",
            },
            id: null,
          });
        }
      }
    }
  );

  // GET /mcp — Streamable HTTP SSE stream
  app.get("/mcp", requireMcpAuth, async (req: Request, res: Response) => {
    const incomingSessionId = req.header("mcp-session-id")?.trim();

    if (incomingSessionId && sessions.has(incomingSessionId)) {
      const entry = sessions.get(incomingSessionId)!;
      entry.lastUsedAt = Date.now();
      try {
        await entry.transport.handleRequest(req, res);
      } catch {
        if (!res.headersSent) {
          res.status(500).json({ error: "sse_error", error_description: "Kon SSE-stream niet openen" });
        }
      }
      return;
    }

    const accept = req.header("accept") || "";
    if (!accept.includes("text/event-stream")) {
      res.status(406).json({
        jsonrpc: "2.0",
        error: { code: -32000, message: "Not Acceptable: Accept header moet text/event-stream bevatten" },
        id: null,
      });
      return;
    }

    // Stateless/post-restart SSE keepalive stream so clients opening GET /mcp don't fail on restart
    res.status(200);
    res.setHeader("Content-Type", "text/event-stream");
    res.setHeader("Cache-Control", "no-cache, no-transform");
    res.setHeader("Connection", "keep-alive");
    res.setHeader("X-Accel-Buffering", "no");
    res.flushHeaders?.();
    res.write(": arnetos-mcp-connected\n\n");

    const ping = setInterval(() => {
      if (!res.writableEnded) {
        res.write(": ping\n\n");
      }
    }, 25_000);
    ping.unref();

    req.on("close", () => {
      clearInterval(ping);
      if (!res.writableEnded) {
        res.end();
      }
    });
  });

  // DELETE /mcp — Session termination
  app.delete("/mcp", requireMcpAuth, async (req: Request, res: Response) => {
    const incomingSessionId = req.header("mcp-session-id")?.trim();

    if (incomingSessionId && sessions.has(incomingSessionId)) {
      const entry = sessions.get(incomingSessionId)!;
      sessions.delete(incomingSessionId);
      try {
        await entry.transport.handleRequest(req, res);
      } catch {
        if (!res.headersSent) {
          res.status(204).end();
        }
      } finally {
        void entry.server.close().catch(() => {});
      }
      return;
    }

    // Unknown/already-closed session: return 204 cleanly so clients can re-initialize without error
    res.status(204).end();
  });

  // Malformed JSON error handler (never leak stacktraces)
  app.use((err: unknown, _req: Request, res: Response, _next: NextFunction) => {
    const status = typeof err === "object" && err !== null && "status" in err ? Number((err as { status: number }).status) : 400;
    if (status === 400) {
      res.status(400).json({ error: "invalid_request", error_description: "Ongeldig verzoek of ongeldige JSON-body" });
      return;
    }
    res.status(500).json({ error: "server_error", error_description: "Interne serverfout" });
  });

  const cleanup = async (): Promise<void> => {
    clearInterval(idleTimer);
    for (const [id, entry] of sessions.entries()) {
      sessions.delete(id);
      await entry.transport.close().catch(() => {});
      await entry.server.close().catch(() => {});
    }
    oauthStore.close();
  };

  return { app, cleanup };
}

export async function startServer(config: ServerConfig): Promise<RunningMcpServer> {
  const { app, cleanup } = createApp(config);

  const httpServer = await new Promise<http.Server>((resolve, reject) => {
    const srv = app.listen(config.port, config.host, () => resolve(srv));
    srv.on("error", reject);
  });

  const addr = httpServer.address() as AddressInfo;
  const boundPort = addr.port;
  const baseUrl = `http://${config.host}:${boundPort}`;

  const close = async (): Promise<void> => {
    await cleanup();
    await new Promise<void>((resolve, reject) => {
      httpServer.close((err) => (err ? reject(err) : resolve()));
      httpServer.closeAllConnections?.();
    });
  };

  return { app, httpServer, port: boundPort, baseUrl, close };
}
