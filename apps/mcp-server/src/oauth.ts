import crypto from "node:crypto";
import express, { type Request, type Response, type Router } from "express";
import type { ServerConfig } from "./config.js";
import {
  randomToken,
  signJwtHs256,
  timingSafeEqualStr,
  verifyJwtHs256,
} from "./jwt.js";
import { OAuthStore, type PendingConsent, type RegisteredClient } from "./oauth-store.js";

export const DEFAULT_SCOPES = ["arnet:read", "arnet:tasks", "arnet:workflows"] as const;
const DEFAULT_SCOPE_STRING = DEFAULT_SCOPES.join(" ");

const DEFAULT_ALLOWED_HTTPS_HOSTS = [
  // Claude (Anthropic)
  "claude.ai",
  "claude.com",
  // ChatGPT (OpenAI)
  "chatgpt.com",
  "openai.com",
  // Gemini / Google OAuth callbacks
  "gemini.google.com",
  "aistudio.google.com",
  "accounts.google.com",
  "developers.google.com",
  "vertexaisearch.cloud.google.com",
  "google.com",
  "googleapis.com",
  "googleusercontent.com",
];

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]", "::1"]);

export interface AuthContext {
  subject: string;
  clientId: string;
  clientName: string;
  scope: string;
  authType: "oauth" | "dev_bearer";
}

function escapeHtml(input: string): string {
  return input
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function hostMatchesAllowlist(hostname: string, allowlist: string[]): boolean {
  const lower = hostname.toLowerCase();
  for (const allowed of allowlist) {
    const clean = allowed.toLowerCase().replace(/^\*\./, "");
    if (!clean) continue;
    if (lower === clean || lower.endsWith(`.${clean}`)) {
      return true;
    }
  }
  return false;
}

export function validateRedirectUri(uri: string, config: ServerConfig): { ok: true; url: URL } | { ok: false; reason: string } {
  if (!uri || uri.length > 1000) {
    return { ok: false, reason: "redirect_uri is leeg of te lang" };
  }
  if (uri.includes("#") || /[\s\x00-\x1f\x7f]/.test(uri)) {
    return { ok: false, reason: "redirect_uri bevat ongeldige tekens of een fragment (#)" };
  }

  let parsed: URL;
  try {
    parsed = new URL(uri);
  } catch {
    return { ok: false, reason: "redirect_uri is geen geldige URL" };
  }

  if (parsed.username || parsed.password) {
    return { ok: false, reason: "redirect_uri mag geen inloggegevens bevatten" };
  }

  // Exact match from explicit env allowlist
  if (config.allowedRedirectUris.includes(uri)) {
    if (parsed.protocol === "https:" || (parsed.protocol === "http:" && LOOPBACK_HOSTS.has(parsed.hostname.toLowerCase()))) {
      return { ok: true, url: parsed };
    }
  }

  const hostname = parsed.hostname.toLowerCase();

  if (parsed.protocol === "http:") {
    if (LOOPBACK_HOSTS.has(hostname)) {
      return { ok: true, url: parsed };
    }
    return { ok: false, reason: "http:// redirect_uri is alleen toegestaan voor localhost / 127.0.0.1" };
  }

  if (parsed.protocol !== "https:") {
    return { ok: false, reason: "redirect_uri moet https:// gebruiken (of http://localhost voor lokaal testen)" };
  }

  if (LOOPBACK_HOSTS.has(hostname)) {
    return { ok: true, url: parsed };
  }

  const allAllowedHosts = [...DEFAULT_ALLOWED_HTTPS_HOSTS, ...config.allowedRedirectHosts];
  if (hostMatchesAllowlist(hostname, allAllowedHosts)) {
    return { ok: true, url: parsed };
  }

  return {
    ok: false,
    reason: `Redirect host '${hostname}' staat niet op de toegestane lijst (voeg eventueel toe via OAUTH_ALLOWED_REDIRECT_HOSTS)`,
  };
}

function validPkceValue(value: string): boolean {
  return value.length >= 43 && value.length <= 128 && /^[A-Za-z0-9\-._~]+$/.test(value);
}

function verifyPkceS256(codeVerifier: string, expectedChallenge: string): boolean {
  if (!validPkceValue(codeVerifier) || !validPkceValue(expectedChallenge)) {
    return false;
  }
  const computed = crypto.createHash("sha256").update(codeVerifier).digest("base64url");
  return timingSafeEqualStr(computed, expectedChallenge);
}

function buildRedirectUrl(baseUri: string, params: Record<string, string | undefined>): string {
  const url = new URL(baseUri);
  for (const [k, v] of Object.entries(params)) {
    if (v !== undefined && v !== "") {
      url.searchParams.set(k, v);
    }
  }
  return url.toString();
}

function renderHtmlPage(res: Response, status: number, title: string, contentHtml: string): void {
  const html = `<!doctype html>
<html lang="nl">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>${escapeHtml(title)} — ArnetOS</title>
  <style>
    :root { color-scheme: dark; }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      min-height: 100vh;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: 20px;
      font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif;
      background: radial-gradient(circle at top, #172554 0%, #090d1c 70%);
      color: #e5edff;
    }
    .card {
      width: 100%;
      max-width: 440px;
      background: rgba(15, 23, 42, 0.92);
      border: 1px solid rgba(148, 163, 184, 0.25);
      border-radius: 16px;
      padding: 28px;
      box-shadow: 0 20px 50px rgba(0, 0, 0, 0.45);
    }
    .badge {
      display: inline-block;
      font-size: 12px;
      font-weight: 600;
      letter-spacing: 0.04em;
      text-transform: uppercase;
      color: #93c5fd;
      background: rgba(59, 130, 246, 0.15);
      border: 1px solid rgba(59, 130, 246, 0.35);
      border-radius: 999px;
      padding: 4px 10px;
      margin-bottom: 12px;
    }
    h1 { margin: 0 0 8px; font-size: 21px; line-height: 1.3; }
    p { margin: 0 0 14px; font-size: 14px; line-height: 1.5; color: #cbd5e1; }
    .meta {
      background: rgba(30, 41, 59, 0.75);
      border: 1px solid rgba(148, 163, 184, 0.2);
      border-radius: 10px;
      padding: 12px 14px;
      margin: 16px 0;
      font-size: 13px;
    }
    .meta div { margin: 4px 0; }
    .meta strong { color: #f8fafc; }
    label { display: block; font-size: 13px; font-weight: 600; margin-bottom: 6px; color: #e2e8f0; }
    input[type="password"] {
      width: 100%;
      padding: 11px 12px;
      border-radius: 10px;
      border: 1px solid rgba(148, 163, 184, 0.35);
      background: #0f172a;
      color: #f8fafc;
      font-size: 15px;
      margin-bottom: 16px;
    }
    input[type="password"]:focus { outline: 2px solid #3b82f6; border-color: #3b82f6; }
    .error {
      background: rgba(239, 68, 68, 0.16);
      border: 1px solid rgba(239, 68, 68, 0.45);
      color: #fecaca;
      border-radius: 10px;
      padding: 10px 12px;
      font-size: 13px;
      margin-bottom: 14px;
    }
    .actions { display: flex; gap: 10px; }
    button {
      flex: 1;
      padding: 11px 14px;
      border-radius: 10px;
      border: 0;
      font-size: 14px;
      font-weight: 600;
      cursor: pointer;
    }
    .approve { background: #2563eb; color: #ffffff; }
    .approve:hover { background: #1d4ed8; }
    .deny { background: rgba(148, 163, 184, 0.18); color: #e2e8f0; }
    .deny:hover { background: rgba(148, 163, 184, 0.28); }
    .foot { margin-top: 14px; font-size: 12px; color: #94a3b8; }
  </style>
</head>
<body>
  <main class="card">
    <div class="badge">ArnetOS Remote MCP</div>
    ${contentHtml}
  </main>
</body>
</html>`;

  res
    .status(status)
    .setHeader("Content-Type", "text/html; charset=utf-8")
    .setHeader("Cache-Control", "no-store")
    .setHeader("X-Frame-Options", "DENY")
    .setHeader("Referrer-Policy", "no-referrer")
    .setHeader(
      "Content-Security-Policy",
      "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'"
    )
    .send(html);
}

function renderConsentForm(res: Response, consent: PendingConsent, errorMessage?: string): void {
  const redirectHost = (() => {
    try {
      return new URL(consent.redirect_uri).host;
    } catch {
      return consent.redirect_uri;
    }
  })();

  const errorBlock = errorMessage
    ? `<div class="error" role="alert">${escapeHtml(errorMessage)}</div>`
    : "";

  const html = `
    <h1>Toegang goedkeuren</h1>
    <p>Een externe AI-client vraagt toegang tot jouw ArnetOS MCP-server.</p>
    ${errorBlock}
    <div class="meta">
      <div><strong>Client:</strong> ${escapeHtml(consent.client_name)}</div>
      <div><strong>Client ID:</strong> <code>${escapeHtml(consent.client_id)}</code></div>
      <div><strong>Callback host:</strong> ${escapeHtml(redirectHost)}</div>
      <div><strong>Scopes:</strong> ${escapeHtml(consent.scope)}</div>
    </div>
    <form method="POST" action="/oauth/authorize" autocomplete="off">
      <input type="hidden" name="request_id" value="${escapeHtml(consent.id)}" />
      <input type="hidden" name="csrf_token" value="${escapeHtml(consent.csrf_token)}" />
      <label for="admin_password">ArnetOS admin-wachtwoord of PIN</label>
      <input id="admin_password" name="admin_password" type="password" placeholder="Voer admin-wachtwoord in" autofocus />
      <div class="actions">
        <button type="submit" name="decision" value="approve" class="approve">Toestaan</button>
        <button type="submit" name="decision" value="deny" class="deny">Weigeren</button>
      </div>
    </form>
    <p class="foot">Alleen jij kunt toegang verlenen. Goedkeuringen met geld of externe acties blijven altijd beschermd door ArnetOS.</p>
  `;

  renderHtmlPage(res, errorMessage ? 401 : 200, "Toegang goedkeuren", html);
}

function parseBasicAuth(headerValue: string | undefined): { clientId: string; clientSecret: string } | null {
  if (!headerValue || !headerValue.startsWith("Basic ")) return null;
  try {
    const decoded = Buffer.from(headerValue.slice(6).trim(), "base64").toString("utf8");
    const sep = decoded.indexOf(":");
    if (sep < 0) return null;
    // RFC 6749 section 2.3.1: client_id and client_secret are form-url-encoded in Basic auth
    const safeDecode = (s: string): string => {
      try {
        return decodeURIComponent(s.replace(/\+/g, " "));
      } catch {
        return s;
      }
    };
    return {
      clientId: safeDecode(decoded.slice(0, sep)),
      clientSecret: safeDecode(decoded.slice(sep + 1)),
    };
  } catch {
    return null;
  }
}

export class OAuthService {
  private readonly failedAttempts = new Map<string, { count: number; resetAt: number }>();

  constructor(
    private readonly config: ServerConfig,
    private readonly store: OAuthStore,
    private readonly onAudit?: (actor: string, action: string, detail: string) => void
  ) {}

  private audit(actor: string, action: string, detail: string): void {
    try {
      this.onAudit?.(actor, action, detail);
    } catch {
      // Never block OAuth flow on audit logging
    }
  }

  getResourceUrl(): string {
    return `${this.config.publicBaseUrl}/mcp`;
  }

  getProtectedResourceMetadata(): Record<string, unknown> {
    return {
      resource: this.getResourceUrl(),
      authorization_servers: [this.config.publicBaseUrl],
      bearer_methods_supported: ["header"],
      scopes_supported: [...DEFAULT_SCOPES],
      resource_name: "ArnetOS Remote MCP",
    };
  }

  getAuthorizationServerMetadata(): Record<string, unknown> {
    const base = this.config.publicBaseUrl;
    return {
      issuer: base,
      authorization_endpoint: `${base}/oauth/authorize`,
      token_endpoint: `${base}/oauth/token`,
      registration_endpoint: `${base}/register`,
      response_types_supported: ["code"],
      response_modes_supported: ["query"],
      grant_types_supported: ["authorization_code", "refresh_token"],
      code_challenge_methods_supported: ["S256"],
      token_endpoint_auth_methods_supported: ["none", "client_secret_post", "client_secret_basic"],
      scopes_supported: [...DEFAULT_SCOPES],
    };
  }

  getWwwAuthenticateHeader(): string {
    return `Bearer resource_metadata="${this.config.publicBaseUrl}/.well-known/oauth-protected-resource"`;
  }

  resolveClient(clientId: string): RegisteredClient | null {
    if (!clientId) return null;
    if (
      this.config.oauthClientId &&
      this.config.oauthClientSecret &&
      timingSafeEqualStr(clientId, this.config.oauthClientId)
    ) {
      return {
        client_id: this.config.oauthClientId,
        client_name: "ArnetOS Static OAuth Client",
        redirect_uris: [],
        token_endpoint_auth_method: "client_secret_post",
        client_secret_hash: null,
        grant_types: ["authorization_code", "refresh_token"],
        response_types: ["code"],
        scope: DEFAULT_SCOPE_STRING,
        created_at: 0,
        revoked_at: null,
        is_static: true,
      };
    }
    return this.store.getClient(clientId);
  }

  private verifyClientAuth(
    client: RegisteredClient,
    providedSecret: string | undefined
  ): boolean {
    if (client.is_static) {
      if (!providedSecret) return false;
      return timingSafeEqualStr(providedSecret, this.config.oauthClientSecret);
    }
    if (client.token_endpoint_auth_method === "none") {
      return true;
    }
    if (!providedSecret) return false;
    return this.store.verifyClientSecret(client, providedSecret);
  }

  private checkRateLimit(ip: string): boolean {
    const now = Date.now();
    const record = this.failedAttempts.get(ip);
    if (!record || record.resetAt < now) {
      return true;
    }
    return record.count < 10;
  }

  private recordFailure(ip: string): void {
    const now = Date.now();
    const existing = this.failedAttempts.get(ip);
    if (!existing || existing.resetAt < now) {
      this.failedAttempts.set(ip, { count: 1, resetAt: now + 15 * 60_000 });
    } else {
      existing.count += 1;
    }
  }

  private clearFailures(ip: string): void {
    this.failedAttempts.delete(ip);
  }

  authenticateBearer(authHeader: string | undefined): AuthContext | null {
    if (!authHeader || !authHeader.startsWith("Bearer ")) {
      return null;
    }
    const token = authHeader.slice(7).trim();
    if (!token) return null;

    // Optional static dev bearer token (active ONLY when set in .env)
    if (this.config.devBearerToken && timingSafeEqualStr(token, this.config.devBearerToken)) {
      return {
        subject: "arnetos-dev-cli",
        clientId: "dev-bearer",
        clientName: "Local Dev CLI",
        scope: DEFAULT_SCOPE_STRING,
        authType: "dev_bearer",
      };
    }

    const claims = verifyJwtHs256(
      token,
      this.config.jwtSecret,
      this.config.publicBaseUrl,
      this.getResourceUrl()
    );
    if (!claims) return null;

    // Ensure DCR client has not been revoked
    if (
      !(
        this.config.oauthClientId &&
        timingSafeEqualStr(claims.client_id, this.config.oauthClientId)
      )
    ) {
      const dcrClient = this.store.getClient(claims.client_id);
      if (!dcrClient || dcrClient.revoked_at !== null) {
        return null;
      }
    }

    return {
      subject: claims.sub,
      clientId: claims.client_id,
      clientName: claims.client_name,
      scope: claims.scope,
      authType: "oauth",
    };
  }

  private issueTokenResponse(input: {
    clientId: string;
    clientName: string;
    scope: string;
    resource: string;
    familyId?: string;
  }): Record<string, unknown> {
    const now = Math.floor(Date.now() / 1000);
    const accessToken = signJwtHs256(
      {
        iss: this.config.publicBaseUrl,
        sub: "arnetos-owner",
        aud: this.getResourceUrl(),
        client_id: input.clientId,
        client_name: input.clientName,
        scope: input.scope,
        iat: now,
        exp: now + this.config.accessTokenTtlSeconds,
        jti: randomToken(16),
      },
      this.config.jwtSecret
    );

    const refreshToken = this.store.issueRefreshToken(
      {
        client_id: input.clientId,
        client_name: input.clientName,
        scope: input.scope,
        resource: input.resource,
        family_id: input.familyId,
      },
      this.config.refreshTokenTtlSeconds
    );

    return {
      access_token: accessToken,
      token_type: "Bearer",
      expires_in: this.config.accessTokenTtlSeconds,
      refresh_token: refreshToken,
      scope: input.scope,
    };
  }

  createRouter(): Router {
    const router = express.Router();

    // RFC 9728 Protected Resource Metadata
    const handleProtectedResource = (_req: Request, res: Response): void => {
      res.setHeader("Cache-Control", "no-store");
      res.json(this.getProtectedResourceMetadata());
    };
    router.get("/.well-known/oauth-protected-resource", handleProtectedResource);
    router.get("/.well-known/oauth-protected-resource/mcp", handleProtectedResource);

    // RFC 8414 Authorization Server Metadata (+ OpenID alias)
    const handleAuthServerMeta = (_req: Request, res: Response): void => {
      res.setHeader("Cache-Control", "no-store");
      res.json(this.getAuthorizationServerMetadata());
    };
    router.get("/.well-known/oauth-authorization-server", handleAuthServerMeta);
    router.get("/.well-known/openid-configuration", handleAuthServerMeta);

    // RFC 7591 Dynamic Client Registration
    router.post("/register", express.json({ limit: "64kb" }), (req: Request, res: Response): void => {
      res.setHeader("Cache-Control", "no-store");
      const body = (req.body && typeof req.body === "object" ? req.body : null) as Record<string, unknown> | null;
      if (!body) {
        res.status(400).json({ error: "invalid_client_metadata", error_description: "JSON body vereist" });
        return;
      }

      const rawUris = body.redirect_uris;
      if (!Array.isArray(rawUris) || rawUris.length === 0 || rawUris.length > 10) {
        res.status(400).json({
          error: "invalid_redirect_uri",
          error_description: "redirect_uris moet een lijst met 1 tot 10 geldige URL's zijn",
        });
        return;
      }

      const redirectUris: string[] = [];
      for (const item of rawUris) {
        if (typeof item !== "string") {
          res.status(400).json({ error: "invalid_redirect_uri", error_description: "redirect_uri moet een string zijn" });
          return;
        }
        const check = validateRedirectUri(item, this.config);
        if (!check.ok) {
          res.status(400).json({ error: "invalid_redirect_uri", error_description: check.reason });
          return;
        }
        redirectUris.push(item);
      }

      const rawMethod = typeof body.token_endpoint_auth_method === "string" ? body.token_endpoint_auth_method : "none";
      if (!["none", "client_secret_post", "client_secret_basic"].includes(rawMethod)) {
        res.status(400).json({
          error: "invalid_client_metadata",
          error_description: "Ondersteunde token_endpoint_auth_method waarden: none, client_secret_post, client_secret_basic",
        });
        return;
      }

      if (this.store.countActiveClients() >= 100) {
        res.status(400).json({
          error: "invalid_client_metadata",
          error_description: "Maximum aantal geregistreerde OAuth-clients bereikt",
        });
        return;
      }
      const oneHourAgo = Math.floor(Date.now() / 1000) - 3600;
      if (this.store.countRecentRegistrations(oneHourAgo) >= 30) {
        res.status(429).json({
          error: "invalid_client_metadata",
          error_description: "Te veel registraties in het afgelopen uur; probeer later opnieuw",
        });
        return;
      }

      const rawName = typeof body.client_name === "string" ? body.client_name : "Remote MCP Client";
      const clientName = rawName.replace(/[\x00-\x1f\x7f]/g, "").trim().slice(0, 80) || "Remote MCP Client";
      const scope =
        typeof body.scope === "string" && body.scope.trim()
          ? body.scope.trim().slice(0, 200)
          : DEFAULT_SCOPE_STRING;

      const { client, plainSecret } = this.store.registerClient({
        client_name: clientName,
        redirect_uris: redirectUris,
        token_endpoint_auth_method: rawMethod as RegisteredClient["token_endpoint_auth_method"],
        scope,
      });

      this.audit("Remote MCP OAuth", "OAuth-client geregistreerd (DCR)", `${client.client_name} (${client.client_id})`);

      const responseBody: Record<string, unknown> = {
        client_id: client.client_id,
        client_id_issued_at: client.created_at,
        client_name: client.client_name,
        redirect_uris: client.redirect_uris,
        grant_types: client.grant_types,
        response_types: client.response_types,
        token_endpoint_auth_method: client.token_endpoint_auth_method,
        scope: client.scope,
      };
      if (plainSecret) {
        responseBody.client_secret = plainSecret;
        responseBody.client_secret_expires_at = 0;
      }

      res.status(201).json(responseBody);
    });

    // GET /oauth/authorize (+ /authorize alias)
    const handleAuthorizeGet = (req: Request, res: Response): void => {
      const clientId = typeof req.query.client_id === "string" ? req.query.client_id.trim() : "";
      const redirectUri = typeof req.query.redirect_uri === "string" ? req.query.redirect_uri.trim() : "";
      const responseType = typeof req.query.response_type === "string" ? req.query.response_type.trim() : "";
      const state = typeof req.query.state === "string" ? req.query.state.slice(0, 512) : "";
      const scope =
        typeof req.query.scope === "string" && req.query.scope.trim()
          ? req.query.scope.trim().slice(0, 200)
          : DEFAULT_SCOPE_STRING;
      const codeChallenge = typeof req.query.code_challenge === "string" ? req.query.code_challenge.trim() : "";
      const codeChallengeMethod =
        typeof req.query.code_challenge_method === "string" ? req.query.code_challenge_method.trim() : "";
      const resource = typeof req.query.resource === "string" ? req.query.resource.trim() : this.getResourceUrl();

      const client = this.resolveClient(clientId);
      if (!client || client.revoked_at !== null) {
        renderHtmlPage(
          res,
          400,
          "Ongeldige client",
          `<h1>Onbekende of ingetrokken client</h1><p>De opgegeven <code>client_id</code> is niet geregistreerd op deze ArnetOS MCP-server.</p>`
        );
        return;
      }

      const redirectCheck = validateRedirectUri(redirectUri, this.config);
      if (!redirectCheck.ok) {
        renderHtmlPage(
          res,
          400,
          "Ongeldige redirect URI",
          `<h1>Ongeldige redirect URI</h1><p>${escapeHtml(redirectCheck.reason)}</p>`
        );
        return;
      }

      // For DCR clients, redirect_uri must match one of the registered redirect_uris exactly
      if (!client.is_static && !client.redirect_uris.includes(redirectUri)) {
        renderHtmlPage(
          res,
          400,
          "Redirect URI komt niet overeen",
          `<h1>Redirect URI komt niet overeen</h1><p>Deze callback-URL hoort niet bij de geregistreerde client.</p>`
        );
        return;
      }

      const redirectError = (error: string, description: string): void => {
        res.redirect(
          302,
          buildRedirectUrl(redirectUri, {
            error,
            error_description: description,
            state,
            iss: this.config.publicBaseUrl,
          })
        );
      };

      if (responseType !== "code") {
        redirectError("unsupported_response_type", "Alleen response_type=code wordt ondersteund");
        return;
      }

      if (codeChallengeMethod !== "S256" || !validPkceValue(codeChallenge)) {
        redirectError("invalid_request", "PKCE met code_challenge_method=S256 is verplicht");
        return;
      }

      const normalizedResource = resource.replace(/\/+$/, "");
      const expectedMcp = this.getResourceUrl().replace(/\/+$/, "");
      const expectedBase = this.config.publicBaseUrl.replace(/\/+$/, "");
      if (normalizedResource && normalizedResource !== expectedMcp && normalizedResource !== expectedBase) {
        redirectError("invalid_target", "Onbekende resource parameter");
        return;
      }

      if (!this.config.adminPassword) {
        renderHtmlPage(
          res,
          503,
          "Server niet geconfigureerd",
          `<h1>Admin-wachtwoord ontbreekt</h1><p>Stel <code>ARNETOS_ADMIN_PASSWORD</code> in via <code>.env</code> om OAuth-goedkeuringen te kunnen verwerken.</p>`
        );
        return;
      }

      const consent = this.store.createConsentRequest({
        client_id: client.client_id,
        client_name: client.client_name,
        redirect_uri: redirectUri,
        state,
        scope,
        code_challenge: codeChallenge,
        code_challenge_method: codeChallengeMethod,
        resource: this.getResourceUrl(),
      });

      renderConsentForm(res, consent);
    };

    router.get("/oauth/authorize", handleAuthorizeGet);
    router.get("/authorize", handleAuthorizeGet);

    // POST /oauth/authorize (+ /authorize alias)
    const handleAuthorizePost = (req: Request, res: Response): void => {
      const body = (req.body && typeof req.body === "object" ? req.body : {}) as Record<string, unknown>;
      const requestId = typeof body.request_id === "string" ? body.request_id.trim() : "";
      const csrfToken = typeof body.csrf_token === "string" ? body.csrf_token.trim() : "";
      const decision = typeof body.decision === "string" ? body.decision.trim() : "";
      const password = typeof body.admin_password === "string" ? body.admin_password : "";

      const consent = this.store.peekConsentRequest(requestId);
      if (!consent) {
        renderHtmlPage(
          res,
          400,
          "Verzoek verlopen",
          `<h1>Inlogverzoek verlopen</h1><p>Dit autorisatieverzoek is verlopen of al gebruikt. Start de koppeling opnieuw vanuit je AI-client.</p>`
        );
        return;
      }

      if (!csrfToken || !timingSafeEqualStr(csrfToken, consent.csrf_token)) {
        renderHtmlPage(res, 403, "Ongeldige sessie", `<h1>Ongeldig verzoek</h1><p>Beveiligingstoken komt niet overeen.</p>`);
        return;
      }

      if (decision === "deny") {
        this.store.consumeConsentRequest(requestId);
        this.audit("Remote MCP OAuth", "Toegang geweigerd", consent.client_name);
        res.redirect(
          302,
          buildRedirectUrl(consent.redirect_uri, {
            error: "access_denied",
            error_description: "Gebruiker heeft toegang geweigerd",
            state: consent.state,
            iss: this.config.publicBaseUrl,
          })
        );
        return;
      }

      const ip = req.ip || req.socket.remoteAddress || "unknown";
      if (!this.checkRateLimit(ip)) {
        renderConsentForm(res, consent, "Te veel mislukte pogingen. Wacht 15 minuten en probeer opnieuw.");
        return;
      }

      if (!this.config.adminPassword || !password || !timingSafeEqualStr(password, this.config.adminPassword)) {
        this.recordFailure(ip);
        this.audit("Remote MCP OAuth", "Mislukte inlogpoging", `Verkeerd wachtwoord voor ${consent.client_name}`);
        renderConsentForm(res, consent, "Onjuist admin-wachtwoord of PIN. Probeer opnieuw.");
        return;
      }

      this.clearFailures(ip);
      const consumed = this.store.consumeConsentRequest(requestId);
      if (!consumed) {
        renderHtmlPage(res, 400, "Verzoek verlopen", `<h1>Inlogverzoek al gebruikt</h1><p>Start de koppeling opnieuw.</p>`);
        return;
      }

      const code = this.store.createAuthCode({
        client_id: consumed.client_id,
        client_name: consumed.client_name,
        redirect_uri: consumed.redirect_uri,
        scope: consumed.scope,
        code_challenge: consumed.code_challenge,
        resource: consumed.resource,
      });

      this.audit("Remote MCP OAuth", "Toegang goedgekeurd", `${consumed.client_name} (${consumed.client_id})`);

      res.redirect(
        302,
        buildRedirectUrl(consumed.redirect_uri, {
          code,
          state: consumed.state,
          iss: this.config.publicBaseUrl,
        })
      );
    };

    const formParser = express.urlencoded({ extended: false, limit: "32kb" });
    router.post("/oauth/authorize", formParser, handleAuthorizePost);
    router.post("/authorize", formParser, handleAuthorizePost);

    // POST /oauth/token (+ /token alias)
    const handleToken = (req: Request, res: Response): void => {
      res.setHeader("Cache-Control", "no-store");
      res.setHeader("Pragma", "no-cache");

      const body = (req.body && typeof req.body === "object" ? req.body : {}) as Record<string, unknown>;
      const basic = parseBasicAuth(req.header("authorization"));

      const grantType = typeof body.grant_type === "string" ? body.grant_type.trim() : "";
      const bodyClientId = typeof body.client_id === "string" ? body.client_id.trim() : "";
      const bodyClientSecret = typeof body.client_secret === "string" ? body.client_secret : undefined;

      if (basic && bodyClientId && basic.clientId !== bodyClientId) {
        res.status(400).json({ error: "invalid_request", error_description: "Dubbele afwijkende client_id" });
        return;
      }

      const clientId = basic?.clientId || bodyClientId;
      const clientSecret = basic?.clientSecret ?? bodyClientSecret;

      const client = this.resolveClient(clientId);
      if (!client || client.revoked_at !== null) {
        res.status(401).json({ error: "invalid_client", error_description: "Onbekende of ingetrokken client" });
        return;
      }

      if (!this.verifyClientAuth(client, clientSecret)) {
        res.status(401).json({ error: "invalid_client", error_description: "Ongeldige client_secret" });
        return;
      }

      const now = Math.floor(Date.now() / 1000);

      if (grantType === "authorization_code") {
        const code = typeof body.code === "string" ? body.code.trim() : "";
        const redirectUri = typeof body.redirect_uri === "string" ? body.redirect_uri.trim() : "";
        const codeVerifier = typeof body.code_verifier === "string" ? body.code_verifier.trim() : "";

        if (!code) {
          res.status(400).json({ error: "invalid_request", error_description: "code ontbreekt" });
          return;
        }

        const record = this.store.consumeAuthCode(code);
        if (!record || record.used === 1) {
          res.status(400).json({ error: "invalid_grant", error_description: "Onbekende of reeds gebruikte autorisatiecode" });
          return;
        }

        if (record.expires_at < now) {
          res.status(400).json({ error: "invalid_grant", error_description: "Autorisatiecode is verlopen" });
          return;
        }

        if (record.client_id !== client.client_id) {
          res.status(400).json({ error: "invalid_grant", error_description: "Autorisatiecode hoort bij een andere client" });
          return;
        }

        if (redirectUri && redirectUri !== record.redirect_uri) {
          res.status(400).json({ error: "invalid_grant", error_description: "redirect_uri komt niet overeen" });
          return;
        }

        if (!verifyPkceS256(codeVerifier, record.code_challenge)) {
          res.status(400).json({ error: "invalid_grant", error_description: "PKCE code_verifier verificatie mislukt" });
          return;
        }

        const tokenPayload = this.issueTokenResponse({
          clientId: client.client_id,
          clientName: client.client_name,
          scope: record.scope,
          resource: record.resource,
        });

        this.audit("Remote MCP OAuth", "Token uitgegeven", `${client.client_name} (${client.client_id})`);
        res.status(200).json(tokenPayload);
        return;
      }

      if (grantType === "refresh_token") {
        const refreshToken = typeof body.refresh_token === "string" ? body.refresh_token.trim() : "";
        if (!refreshToken) {
          res.status(400).json({ error: "invalid_request", error_description: "refresh_token ontbreekt" });
          return;
        }

        const record = this.store.getRefreshToken(refreshToken);
        if (!record) {
          res.status(400).json({ error: "invalid_grant", error_description: "Onbekende refresh token" });
          return;
        }

        if (record.revoked === 1) {
          // Reuse detection: revoke entire family
          this.store.revokeRefreshFamily(record.family_id);
          this.audit("Remote MCP OAuth", "Hergebruikte refresh token gedetecteerd", `${record.client_name}: sessiefamilie ingetrokken`);
          res.status(400).json({ error: "invalid_grant", error_description: "Refresh token is al gebruikt en ingetrokken" });
          return;
        }

        if (record.expires_at < now || record.client_id !== client.client_id) {
          res.status(400).json({ error: "invalid_grant", error_description: "Refresh token is verlopen of hoort niet bij deze client" });
          return;
        }

        this.store.revokeRefreshToken(record.token_hash);
        const tokenPayload = this.issueTokenResponse({
          clientId: client.client_id,
          clientName: client.client_name,
          scope: record.scope,
          resource: record.resource,
          familyId: record.family_id,
        });
        res.status(200).json(tokenPayload);
        return;
      }

      res.status(400).json({
        error: "unsupported_grant_type",
        error_description: "Alleen authorization_code en refresh_token worden ondersteund",
      });
    };

    const tokenBodyParsers = [
      express.urlencoded({ extended: false, limit: "32kb" }),
      express.json({ limit: "32kb" }),
    ];
    router.post("/oauth/token", ...tokenBodyParsers, handleToken);
    router.post("/token", ...tokenBodyParsers, handleToken);

    return router;
  }
}
