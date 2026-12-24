import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import type { AddressInfo } from "node:net";
import os from "node:os";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { REPO_ROOT, type ServerConfig } from "./config.js";
import { startServer } from "./server.js";

function pkcePair(): { verifier: string; challenge: string } {
  const verifier = crypto.randomBytes(32).toString("base64url");
  const challenge = crypto.createHash("sha256").update(verifier).digest("base64url");
  return { verifier, challenge };
}

function createTestArnetDatabase(dataDir: string): void {
  fs.mkdirSync(dataDir, { recursive: true });
  const dbPath = path.join(dataDir, "arnet.db");
  const db = new DatabaseSync(dbPath);
  const now = new Date().toISOString().replace(/\.\d{3}Z$/, "Z");

  db.exec(`
    CREATE TABLE agents (
      id TEXT PRIMARY KEY,
      name TEXT NOT NULL,
      role TEXT NOT NULL,
      phase INTEGER NOT NULL DEFAULT 1,
      auto_limit_cents INTEGER NOT NULL DEFAULT 0,
      hard_limit_cents INTEGER,
      status TEXT NOT NULL DEFAULT 'actief',
      specialism TEXT NOT NULL DEFAULT ''
    );
    CREATE TABLE tasks (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      agent_id TEXT NOT NULL,
      title TEXT NOT NULL,
      detail TEXT NOT NULL DEFAULT '',
      status TEXT NOT NULL,
      demo INTEGER NOT NULL DEFAULT 0,
      result TEXT,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL
    );
    CREATE TABLE approvals (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      task_id INTEGER NOT NULL,
      agent_id TEXT NOT NULL,
      kind TEXT NOT NULL,
      title TEXT NOT NULL,
      detail TEXT NOT NULL,
      amount_cents INTEGER,
      platform TEXT,
      status TEXT NOT NULL,
      reason TEXT,
      day TEXT NOT NULL,
      created_at TEXT NOT NULL
    );
    CREATE TABLE work_items (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      parent_id INTEGER,
      root_id INTEGER,
      agent_id TEXT NOT NULL,
      task_id INTEGER,
      title TEXT NOT NULL,
      description TEXT NOT NULL,
      required_outputs TEXT NOT NULL DEFAULT '',
      acceptance_criteria TEXT NOT NULL DEFAULT '',
      priority INTEGER NOT NULL DEFAULT 2,
      state TEXT NOT NULL,
      depends_on TEXT NOT NULL DEFAULT '[]',
      permissions TEXT NOT NULL DEFAULT '{}',
      attempts INTEGER NOT NULL DEFAULT 0,
      max_attempts INTEGER NOT NULL DEFAULT 3,
      steps_used INTEGER NOT NULL DEFAULT 0,
      result TEXT,
      evidence TEXT NOT NULL DEFAULT '[]',
      next_action TEXT NOT NULL DEFAULT '',
      pending TEXT,
      approval_id INTEGER,
      lease_until TEXT,
      created_by TEXT NOT NULL,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL
    );
    CREATE TABLE work_steps (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      item_id INTEGER NOT NULL,
      at TEXT NOT NULL,
      kind TEXT NOT NULL,
      tool TEXT,
      input TEXT,
      output TEXT NOT NULL,
      ok INTEGER NOT NULL
    );
    CREATE TABLE workflows (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      name TEXT NOT NULL,
      description TEXT NOT NULL DEFAULT '',
      plan TEXT NOT NULL,
      uses INTEGER NOT NULL DEFAULT 0,
      last_used_at TEXT,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL
    );
    CREATE TABLE learn_sources (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      kind TEXT NOT NULL,
      title TEXT NOT NULL,
      origin TEXT NOT NULL,
      scope TEXT NOT NULL,
      agents TEXT NOT NULL DEFAULT '[]',
      content_hash TEXT NOT NULL,
      quality INTEGER NOT NULL DEFAULT 80,
      quality_note TEXT NOT NULL DEFAULT '',
      flagged INTEGER NOT NULL DEFAULT 0,
      active INTEGER NOT NULL DEFAULT 1,
      chars INTEGER NOT NULL DEFAULT 100,
      analyzed INTEGER NOT NULL DEFAULT 1,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL
    );
    CREATE TABLE learn_chunks (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      source_id INTEGER NOT NULL,
      position INTEGER NOT NULL,
      text TEXT NOT NULL
    );
    CREATE TABLE relations (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      name TEXT NOT NULL,
      kind TEXT NOT NULL DEFAULT 'klant',
      email TEXT NOT NULL DEFAULT ''
    );
    CREATE TABLE shopify_products (
      id TEXT PRIMARY KEY,
      title TEXT NOT NULL,
      status TEXT NOT NULL DEFAULT 'active',
      price_cents INTEGER
    );
  `);

  const insertAgent = db.prepare(
    "INSERT INTO agents (id, name, role, phase, status, specialism) VALUES (?, ?, ?, ?, 'actief', ?)"
  );
  insertAgent.run("ceo", "CEO", "Overzicht en coördinatie", 1, "Strategie");
  insertAgent.run("shopify", "Shopify", "Webshop en voorraad", 2, "E-commerce");
  insertAgent.run("creative", "Creative", "Beeld en video", 3, "Creatie");
  insertAgent.run("marketing", "Marketing", "Campagnes en groei", 4, "Groei");
  insertAgent.run("finance", "Finance", "Cijfers en marges", 5, "Financiën");

  db.prepare(
    "INSERT INTO learn_sources (kind, title, origin, scope, content_hash, created_at, updated_at) VALUES ('document', 'ArnetOS Merkboek', 'intern', 'organisatie', 'hash1', ?, ?)"
  ).run(now, now);
  db.prepare("INSERT INTO learn_chunks (source_id, position, text) VALUES (1, 0, 'ArnetOS richt zich op duurzame e-commerce groei en duidelijke marges.')").run();
  db.prepare("INSERT INTO relations (name, kind, email) VALUES ('Acme BV', 'klant', 'info@acme.example')").run();
  db.prepare("INSERT INTO shopify_products (id, title, status, price_cents) VALUES ('prod_1', 'Arnet Starter Kit', 'active', 4900)").run();

  db.close();

  fs.writeFileSync(
    path.join(dataDir, "runtime.json"),
    JSON.stringify({ version: "1.0.0-test", last_tick: now, interval_secs: 15 }),
    "utf8"
  );
}

function extractHiddenInput(html: string, name: string): string {
  const re = new RegExp(`name="${name}"\\s+value="([^"]+)"`, "i");
  const match = html.match(re);
  assert.ok(match, `Verwacht hidden input '${name}' in consent HTML`);
  return match[1];
}

function hasForbiddenSchemaKeywords(node: unknown): boolean {
  if (!node || typeof node !== "object") return false;
  if (Array.isArray(node)) return node.some(hasForbiddenSchemaKeywords);
  for (const [key, val] of Object.entries(node as Record<string, unknown>)) {
    if (key === "oneOf" || key === "anyOf") return true;
    if (hasForbiddenSchemaKeywords(val)) return true;
  }
  return false;
}

async function runOAuthConsentFlow(params: {
  baseUrl: string;
  publicBaseUrl: string;
  clientId: string;
  redirectUri: string;
  adminPassword: string;
  challenge: string;
  state: string;
}): Promise<{ code: string; returnedState: string }> {
  const authUrl = new URL(`${params.baseUrl}/oauth/authorize`);
  authUrl.searchParams.set("response_type", "code");
  authUrl.searchParams.set("client_id", params.clientId);
  authUrl.searchParams.set("redirect_uri", params.redirectUri);
  authUrl.searchParams.set("code_challenge", params.challenge);
  authUrl.searchParams.set("code_challenge_method", "S256");
  authUrl.searchParams.set("state", params.state);
  authUrl.searchParams.set("resource", `${params.publicBaseUrl}/mcp`);

  const getRes = await fetch(authUrl, { redirect: "manual" });
  assert.equal(getRes.status, 200, "GET /oauth/authorize moet consent-pagina (200) tonen");
  assert.equal(getRes.headers.get("x-frame-options"), "DENY");
  const html = await getRes.text();
  const requestId = extractHiddenInput(html, "request_id");
  const csrfToken = extractHiddenInput(html, "csrf_token");

  // Wrong password must fail with 401 and keep request alive
  const badForm = new URLSearchParams({
    request_id: requestId,
    csrf_token: csrfToken,
    admin_password: "verkeerd-wachtwoord",
    decision: "approve",
  });
  const badRes = await fetch(`${params.baseUrl}/oauth/authorize`, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded" },
    body: badForm,
    redirect: "manual",
  });
  assert.equal(badRes.status, 401, "Onjuist admin-wachtwoord moet 401 geven");

  // Correct password approves and redirects with code
  const okForm = new URLSearchParams({
    request_id: requestId,
    csrf_token: csrfToken,
    admin_password: params.adminPassword,
    decision: "approve",
  });
  const okRes = await fetch(`${params.baseUrl}/oauth/authorize`, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded" },
    body: okForm,
    redirect: "manual",
  });
  assert.equal(okRes.status, 302, "Goedgekeurde consent moet 302 redirect geven");
  const location = okRes.headers.get("location");
  assert.ok(location, "Location header moet aanwezig zijn");
  const parsed = new URL(location);
  const code = parsed.searchParams.get("code");
  const returnedState = parsed.searchParams.get("state") || "";
  assert.ok(code, "Redirect moet autorisatiecode bevatten");
  assert.equal(parsed.searchParams.get("iss"), params.publicBaseUrl);
  return { code, returnedState };
}

async function main(): Promise<void> {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "arnet-mcp-verify-"));
  const arnetDataDir = path.join(tmpDir, "arnet-os");
  const oauthDbPath = path.join(tmpDir, "oauth.db");
  const PUBLIC_BASE_URL = "https://mcp.arnetos-verify.example";
  const ADMIN_PASSWORD = "test-admin-pin-2026!";
  const STATIC_CLIENT_ID = "arnetos-static-client";
  const STATIC_CLIENT_SECRET = "arnetos-static-secret-9876543210";
  const DEV_TOKEN = "arnetos-dev-cli-token-xyz";

  createTestArnetDatabase(arnetDataDir);

  // Mock lokale ArnetOS Rust-kern webhook-server om de /webhooks/whatsapp proxy te verifiëren
  let capturedSig = "";
  let capturedRawBody = "";
  const mockCoreWebhook = http.createServer((req, res) => {
    if (req.method === "GET" && req.url?.startsWith("/webhooks/whatsapp")) {
      const u = new URL(req.url, "http://127.0.0.1");
      if (u.searchParams.get("hub.verify_token") === "verify-tok-test") {
        res.writeHead(200, { "Content-Type": "text/plain; charset=utf-8" });
        res.end(u.searchParams.get("hub.challenge") || "");
        return;
      }
      res.writeHead(403, { "Content-Type": "application/json" });
      res.end(JSON.stringify({ error: "forbidden" }));
      return;
    }
    if (req.method === "POST" && req.url === "/webhooks/whatsapp") {
      capturedSig = String(req.headers["x-hub-signature-256"] || "");
      const chunks: Buffer[] = [];
      req.on("data", (c: Buffer) => chunks.push(c));
      req.on("end", () => {
        capturedRawBody = Buffer.concat(chunks).toString("utf8");
        res.writeHead(200, { "Content-Type": "application/json" });
        res.end(JSON.stringify({ ok: true, accepted: 1 }));
      });
      return;
    }
    res.writeHead(404).end();
  });
  await new Promise<void>((resolve) => mockCoreWebhook.listen(0, "127.0.0.1", resolve));
  const mockCorePort = (mockCoreWebhook.address() as AddressInfo).port;

  const config: ServerConfig = {
    port: 0,
    host: "127.0.0.1",
    publicBaseUrl: PUBLIC_BASE_URL,
    oauthClientId: STATIC_CLIENT_ID,
    oauthClientSecret: STATIC_CLIENT_SECRET,
    adminPassword: ADMIN_PASSWORD,
    jwtSecret: "super-secret-jwt-signing-key-for-automated-verification-2026",
    devBearerToken: DEV_TOKEN,
    allowedRedirectUris: [],
    allowedRedirectHosts: [],
    oauthDbPath,
    arnetDataDir,
    arnetConfigDir: arnetDataDir,
    arnetWorkflowsJson: path.join(REPO_ROOT, "crates", "arnet-core", "data", "werkstromen.json"),
    arnetCoreHttpUrl: `http://127.0.0.1:${mockCorePort}`,
    accessTokenTtlSeconds: 3600,
    refreshTokenTtlSeconds: 86400,
    sessionIdleTtlMs: 3600_000,
  };

  let srv = await startServer(config);
  let passed = 0;
  const check = (label: string) => {
    passed += 1;
    console.log(`  [PASS ${passed}] ${label}`);
  };

  try {
    console.log("Start ArnetOS Remote MCP verificatie...\n");

    // 1. Health & OAuth Discovery
    const healthRes = await fetch(`${srv.baseUrl}/health`);
    assert.equal(healthRes.status, 200);
    const health = (await healthRes.json()) as Record<string, unknown>;
    assert.equal(health.ok, true);
    assert.equal(health.arnet_db_available, true);
    assert.equal(health.oauth_static_client_configured, true);
    check("GET /health retourneert geldige status en ArnetOS DB connectiviteit");

    for (const wellKnown of [
      "/.well-known/oauth-protected-resource",
      "/.well-known/oauth-protected-resource/mcp",
    ]) {
      const r = await fetch(`${srv.baseUrl}${wellKnown}`);
      assert.equal(r.status, 200, wellKnown);
      const body = (await r.json()) as Record<string, unknown>;
      assert.equal(body.resource, `${PUBLIC_BASE_URL}/mcp`);
      assert.deepEqual(body.authorization_servers, [PUBLIC_BASE_URL]);
    }
    check("GET /.well-known/oauth-protected-resource (+ /mcp) volgt RFC 9728");

    const asMetaRes = await fetch(`${srv.baseUrl}/.well-known/oauth-authorization-server`);
    assert.equal(asMetaRes.status, 200);
    const asMeta = (await asMetaRes.json()) as Record<string, unknown>;
    assert.equal(asMeta.issuer, PUBLIC_BASE_URL);
    assert.equal(asMeta.authorization_endpoint, `${PUBLIC_BASE_URL}/oauth/authorize`);
    assert.equal(asMeta.token_endpoint, `${PUBLIC_BASE_URL}/oauth/token`);
    assert.equal(asMeta.registration_endpoint, `${PUBLIC_BASE_URL}/register`);
    assert.deepEqual(asMeta.code_challenge_methods_supported, ["S256"]);
    check("GET /.well-known/oauth-authorization-server volgt RFC 8414 (incl. S256 & DCR)");

    // 2. CORS preflight & exposed headers
    const corsRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "OPTIONS",
      headers: { Origin: "https://claude.ai" },
    });
    assert.equal(corsRes.status, 204);
    const allowHeaders = (corsRes.headers.get("access-control-allow-headers") || "").toLowerCase();
    for (const h of ["authorization", "content-type", "accept", "mcp-session-id", "mcp-protocol-version"]) {
      assert.ok(allowHeaders.includes(h), `CORS allow-headers mist ${h}`);
    }
    const exposeHeaders = (corsRes.headers.get("access-control-expose-headers") || "").toLowerCase();
    assert.ok(exposeHeaders.includes("mcp-session-id"), "CORS expose-headers mist Mcp-Session-Id");
    check("CORS preflight & headers staan alle verplichte MCP-headers toe en exposeren Mcp-Session-Id");

    // 3. 401 Challenge on unauthorized /mcp
    const unauthRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "POST",
      headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/list" }),
    });
    assert.equal(unauthRes.status, 401);
    assert.equal(
      unauthRes.headers.get("www-authenticate"),
      `Bearer resource_metadata="${PUBLIC_BASE_URL}/.well-known/oauth-protected-resource"`
    );
    check("Ongeautoriseerde POST /mcp geeft 401 met exacte WWW-Authenticate header");

    // 4. DCR (RFC 7591) + redirect validation + persistence across server restart + PKCE S256
    const evilReg = await fetch(`${srv.baseUrl}/register`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ client_name: "Evil", redirect_uris: ["https://evil.example/cb"] }),
    });
    assert.equal(evilReg.status, 400, "Niet-toegestane redirect host moet worden geweigerd");

    const claudeRedirect = "https://claude.ai/api/mcp/auth_callback";
    const chatgptRedirect = "https://chatgpt.com/connector_platform_oauth_redirect";
    const dcrRes = await fetch(`${srv.baseUrl}/register`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        client_name: "Claude Remote Test",
        redirect_uris: [claudeRedirect, chatgptRedirect],
        token_endpoint_auth_method: "none",
      }),
    });
    assert.equal(dcrRes.status, 201);
    const dcrClient = (await dcrRes.json()) as { client_id: string };
    assert.ok(dcrClient.client_id.startsWith("arnet_dcr_"));

    // Restart server to verify SQLite persistence of DCR clients!
    await srv.close();
    srv = await startServer(config);

    // Run DCR PKCE S256 flow after restart
    const dcrPkce = pkcePair();
    const dcrAuth = await runOAuthConsentFlow({
      baseUrl: srv.baseUrl,
      publicBaseUrl: PUBLIC_BASE_URL,
      clientId: dcrClient.client_id,
      redirectUri: claudeRedirect,
      adminPassword: ADMIN_PASSWORD,
      challenge: dcrPkce.challenge,
      state: "dcr-state-1",
    });
    assert.equal(dcrAuth.returnedState, "dcr-state-1");

    // Wrong verifier must fail & burn the code
    const badVerifierRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "authorization_code",
        code: dcrAuth.code,
        client_id: dcrClient.client_id,
        redirect_uri: claudeRedirect,
        code_verifier: "x".repeat(48),
      }),
    });
    assert.equal(badVerifierRes.status, 400);

    // Clean DCR token exchange + refresh rotation
    const dcrAuth2 = await runOAuthConsentFlow({
      baseUrl: srv.baseUrl,
      publicBaseUrl: PUBLIC_BASE_URL,
      clientId: dcrClient.client_id,
      redirectUri: chatgptRedirect,
      adminPassword: ADMIN_PASSWORD,
      challenge: dcrPkce.challenge,
      state: "dcr-state-2",
    });
    const dcrTokenRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "authorization_code",
        code: dcrAuth2.code,
        client_id: dcrClient.client_id,
        redirect_uri: chatgptRedirect,
        code_verifier: dcrPkce.verifier,
      }),
    });
    assert.equal(dcrTokenRes.status, 200);
    const dcrTokens = (await dcrTokenRes.json()) as { access_token: string; refresh_token: string; token_type: string };
    assert.equal(dcrTokens.token_type, "Bearer");
    assert.ok(dcrTokens.access_token.split(".").length === 3);

    const refreshRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "refresh_token",
        refresh_token: dcrTokens.refresh_token,
        client_id: dcrClient.client_id,
      }),
    });
    assert.equal(refreshRes.status, 200);
    const rotated = (await refreshRes.json()) as { access_token: string; refresh_token: string };
    assert.notEqual(rotated.refresh_token, dcrTokens.refresh_token);

    // Reusing old refresh token must fail (reuse detection)
    const replayRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "refresh_token",
        refresh_token: dcrTokens.refresh_token,
        client_id: dcrClient.client_id,
      }),
    });
    assert.equal(replayRes.status, 400);
    check("DCR (POST /register) overleeft herstart en slaagt volledig met PKCE S256 + refresh token rotatie");

    // 5. Static OAuth Client (Gemini / manual Claude / ChatGPT) with PKCE S256 (client_secret_post & client_secret_basic)
    const geminiRedirect = "https://gemini.google.com/oauth/callback";
    const staticPkce = pkcePair();
    const staticAuth = await runOAuthConsentFlow({
      baseUrl: srv.baseUrl,
      publicBaseUrl: PUBLIC_BASE_URL,
      clientId: STATIC_CLIENT_ID,
      redirectUri: geminiRedirect,
      adminPassword: ADMIN_PASSWORD,
      challenge: staticPkce.challenge,
      state: "gemini-state-1",
    });

    // Reject wrong secret
    const wrongSecretRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "authorization_code",
        code: staticAuth.code,
        client_id: STATIC_CLIENT_ID,
        client_secret: "fout-geheim",
        redirect_uri: geminiRedirect,
        code_verifier: staticPkce.verifier,
      }),
    });
    assert.equal(wrongSecretRes.status, 401);

    // Valid client_secret_post
    const staticTokenRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        grant_type: "authorization_code",
        code: staticAuth.code,
        client_id: STATIC_CLIENT_ID,
        client_secret: STATIC_CLIENT_SECRET,
        redirect_uri: geminiRedirect,
        code_verifier: staticPkce.verifier,
      }),
    });
    assert.equal(staticTokenRes.status, 200);
    const staticTokens = (await staticTokenRes.json()) as { access_token: string; refresh_token: string };
    assert.ok(staticTokens.access_token);

    // Valid client_secret_basic on refresh_token
    const basicHeader = `Basic ${Buffer.from(`${STATIC_CLIENT_ID}:${STATIC_CLIENT_SECRET}`).toString("base64")}`;
    const basicRefreshRes = await fetch(`${srv.baseUrl}/oauth/token`, {
      method: "POST",
      headers: {
        "Content-Type": "application/x-www-form-urlencoded",
        Authorization: basicHeader,
      },
      body: new URLSearchParams({
        grant_type: "refresh_token",
        refresh_token: staticTokens.refresh_token,
      }),
    });
    assert.equal(basicRefreshRes.status, 200);
    check("Statische OAuth-client (OAUTH_CLIENT_ID + SECRET) werkt met PKCE S256 via zowel POST als Basic auth");

    // 6. Optional MCP_DEV_BEARER_TOKEN
    const devRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json, text/event-stream",
        Authorization: `Bearer ${DEV_TOKEN}`,
      },
      body: JSON.stringify({ jsonrpc: "2.0", id: 99, method: "ping" }),
    });
    assert.equal(devRes.status, 200);
    check("Optionele MCP_DEV_BEARER_TOKEN werkt voor lokaal testen");

    // 7. Streamable HTTP MCP: initialize, tools/list, tools/call, stateless & post-restart recovery, GET, DELETE
    const accessToken = staticTokens.access_token;

    const initRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json, text/event-stream",
        Authorization: `Bearer ${accessToken}`,
      },
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: 1,
        method: "initialize",
        params: {
          protocolVersion: "2025-03-26",
          capabilities: {},
          clientInfo: { name: "verify-suite", version: "1.0.0" },
        },
      }),
    });
    assert.equal(initRes.status, 200);
    const sessionId = initRes.headers.get("mcp-session-id");
    assert.ok(sessionId, "initialize moet Mcp-Session-Id header teruggeven");
    const initJson = (await initRes.json()) as { result: { serverInfo: { name: string } } };
    assert.equal(initJson.result.serverInfo.name, "arnetos-remote-mcp");

    const notifRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json, text/event-stream",
        Authorization: `Bearer ${accessToken}`,
        "Mcp-Session-Id": sessionId,
      },
      body: JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }),
    });
    assert.equal(notifRes.status, 202);
    check("Streamable HTTP initialize + notifications/initialized met Mcp-Session-Id geslaagd");

    const listRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json, text/event-stream",
        Authorization: `Bearer ${accessToken}`,
        "Mcp-Session-Id": sessionId,
      },
      body: JSON.stringify({ jsonrpc: "2.0", id: 2, method: "tools/list" }),
    });
    assert.equal(listRes.status, 200);
    const listJson = (await listRes.json()) as {
      result: {
        tools: Array<{
          name: string;
          description?: string;
          inputSchema?: Record<string, unknown>;
          annotations?: Record<string, unknown>;
        }>;
      };
    };
    assert.ok(listJson.result.tools.length >= 8, "Verwacht minimaal 8 ArnetOS tools");
    for (const tool of listJson.result.tools) {
      assert.ok(tool.description && tool.description.length > 10, `Tool ${tool.name} mist beschrijving`);
      assert.equal(
        hasForbiddenSchemaKeywords(tool.inputSchema),
        false,
        `Tool ${tool.name} schema bevat oneOf/anyOf`
      );
      for (const ann of ["readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint"]) {
        assert.equal(
          typeof tool.annotations?.[ann],
          "boolean",
          `Tool ${tool.name} mist boolean annotation '${ann}'`
        );
      }
    }
    check(`tools/list retourneert ${listJson.result.tools.length} tools met platte schema's en volledige annotations`);

    const callTool = async (id: number, name: string, args: Record<string, unknown>, sessHeader?: string) => {
      const headers: Record<string, string> = {
        "Content-Type": "application/json",
        Accept: "application/json, text/event-stream",
        Authorization: `Bearer ${accessToken}`,
      };
      if (sessHeader) headers["Mcp-Session-Id"] = sessHeader;
      const r = await fetch(`${srv.baseUrl}/mcp`, {
        method: "POST",
        headers,
        body: JSON.stringify({
          jsonrpc: "2.0",
          id,
          method: "tools/call",
          params: { name, arguments: args },
        }),
      });
      assert.equal(r.status, 200, `tools/call ${name} moet HTTP 200 geven`);
      return (await r.json()) as { result: { isError?: boolean; content: Array<{ text: string }> } };
    };

    // Read status & templates
    const statusOut = await callTool(3, "arnet_system_status", {}, sessionId);
    assert.equal(statusOut.result.isError, false);
    assert.ok(statusOut.result.content[0].text.includes('"active_agents": 5'));

    const wfListOut = await callTool(4, "arnet_list_workflows", { kind: "templates" }, sessionId);
    assert.equal(wfListOut.result.isError, false);
    assert.ok(wfListOut.result.content[0].text.includes("ingebouwd:product-lanceren"));

    // Start a real multi-step workflow from werkstromen.json
    const startWfOut = await callTool(
      5,
      "arnet_start_workflow",
      {
        workflow_id: "ingebouwd:product-lanceren",
        field_values_json: JSON.stringify({ product: "ArnetPro Sneaker" }),
      },
      sessionId
    );
    assert.equal(startWfOut.result.isError, false);
    const startedData = JSON.parse(startWfOut.result.content[0].text) as { root_work_item_id: number; steps: unknown[] };
    assert.ok(startedData.root_work_item_id > 0);
    assert.equal(startedData.steps.length, 3);

    // Inspect workflow status & search
    const wfStatusOut = await callTool(6, "arnet_get_workflow_status", { work_item_id: startedData.root_work_item_id }, sessionId);
    assert.equal(wfStatusOut.result.isError, false);
    assert.ok(wfStatusOut.result.content[0].text.includes("ArnetPro Sneaker"));

    const searchOut = await callTool(7, "arnet_search_data", { query: "ArnetPro", scope: "all" }, sessionId);
    assert.equal(searchOut.result.isError, false);
    assert.ok(searchOut.result.content[0].text.includes("ArnetPro Sneaker"));

    // Cancel workflow cleanly
    const cancelOut = await callTool(8, "arnet_cancel_workflow", { work_item_id: startedData.root_work_item_id }, sessionId);
    assert.equal(cancelOut.result.isError, false);
    assert.ok(cancelOut.result.content[0].text.includes('"state": "CANCELLED"'));

    // Error handling check (no stacktrace leaked)
    const errOut = await callTool(9, "arnet_get_workflow_status", { work_item_id: 999999 }, sessionId);
    assert.equal(errOut.result.isError, true);
    assert.ok(!errOut.result.content[0].text.includes("at "), "Foutmelding mag geen stacktrace lekken");
    check("tools/call slaagt voor systeemstatus, workflows oplijsten/starten/inspecteren/zoeken/annuleren en nette foutafhandeling");

    // Stateless request (no Mcp-Session-Id) + stale Mcp-Session-Id recovery (simulates cloud client after restart)
    const statelessOut = await callTool(10, "arnet_list_agents", {});
    assert.equal(statelessOut.result.isError, false);
    assert.ok(statelessOut.result.content[0].text.includes("Shopify"));

    const staleOut = await callTool(11, "arnet_list_agents", {}, "stale-session-id-from-before-restart");
    assert.equal(staleOut.result.isError, false);
    assert.ok(staleOut.result.content[0].text.includes("Marketing"));
    check("Stateless requests en stale Mcp-Session-Id (na herstart) werken zonder vastlopen");

    // GET /mcp (SSE stream) and DELETE /mcp (session teardown)
    const abortCtrl = new AbortController();
    const sseRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "GET",
      headers: {
        Accept: "text/event-stream",
        Authorization: `Bearer ${accessToken}`,
        "Mcp-Session-Id": sessionId,
      },
      signal: abortCtrl.signal,
    });
    assert.equal(sseRes.status, 200);
    assert.ok((sseRes.headers.get("content-type") || "").includes("text/event-stream"));
    abortCtrl.abort();

    const delRes = await fetch(`${srv.baseUrl}/mcp`, {
      method: "DELETE",
      headers: {
        Authorization: `Bearer ${accessToken}`,
        "Mcp-Session-Id": sessionId,
      },
    });
    assert.ok(delRes.status === 200 || delRes.status === 204);
    check("Streamable HTTP GET /mcp (SSE) en DELETE /mcp sessiebeëindiging werken correct");

    // 14. WhatsApp webhook proxy (GET challenge + POST met exacte ruwe body & X-Hub-Signature-256)
    const waGet = await fetch(
      `${srv.baseUrl}/webhooks/whatsapp?hub.mode=subscribe&hub.verify_token=verify-tok-test&hub.challenge=CHAL_1234`
    );
    assert.equal(waGet.status, 200);
    assert.equal(await waGet.text(), "CHAL_1234");

    const waRaw = '{"entry":[{"changes":[{"value":{"messages":[{"id":"wamid.proxy.1"}]}}]}]}';
    const waSig = `sha256=${crypto.createHmac("sha256", "test-secret").update(waRaw).digest("hex")}`;
    const waPost = await fetch(`${srv.baseUrl}/webhooks/whatsapp`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-Hub-Signature-256": waSig,
      },
      body: waRaw,
    });
    assert.equal(waPost.status, 200);
    assert.equal(capturedSig, waSig);
    assert.equal(capturedRawBody, waRaw);
    check("WhatsApp webhook-proxy (/webhooks/whatsapp) behoudt GET-challenge, ruwe body en X-Hub-Signature-256");

    console.log(`\nAlle ${passed} verificatiecontroles zijn GESLAAGD!`);
  } finally {
    await srv.close();
    await new Promise<void>((resolve) => mockCoreWebhook.close(() => resolve()));
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error("\nVERIFICATIE MISLUKT:", err);
  process.exit(1);
});
