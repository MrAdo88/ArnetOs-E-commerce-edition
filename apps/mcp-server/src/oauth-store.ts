import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { randomToken, sha256Hex, timingSafeEqualStr } from "./jwt.js";

export interface RegisteredClient {
  client_id: string;
  client_name: string;
  redirect_uris: string[];
  token_endpoint_auth_method: "none" | "client_secret_post" | "client_secret_basic";
  client_secret_hash: string | null;
  grant_types: string[];
  response_types: string[];
  scope: string;
  created_at: number;
  revoked_at: number | null;
  is_static?: boolean;
}

export interface PendingConsent {
  id: string;
  csrf_token: string;
  client_id: string;
  client_name: string;
  redirect_uri: string;
  state: string;
  scope: string;
  code_challenge: string;
  code_challenge_method: string;
  resource: string;
  expires_at: number;
}

export interface AuthCodeRecord {
  code_hash: string;
  client_id: string;
  client_name: string;
  redirect_uri: string;
  scope: string;
  code_challenge: string;
  resource: string;
  expires_at: number;
  used: number;
}

export interface RefreshTokenRecord {
  token_hash: string;
  family_id: string;
  client_id: string;
  client_name: string;
  scope: string;
  resource: string;
  expires_at: number;
  revoked: number;
}

export class OAuthStore {
  private readonly db: DatabaseSync;

  constructor(dbPath: string) {
    const dir = path.dirname(dbPath);
    if (dbPath !== ":memory:") {
      fs.mkdirSync(dir, { recursive: true });
    }
    this.db = new DatabaseSync(dbPath);
    this.db.exec("PRAGMA journal_mode = WAL;");
    this.db.exec("PRAGMA busy_timeout = 5000;");
    this.migrate();
  }

  private migrate(): void {
    this.db.exec(`
      CREATE TABLE IF NOT EXISTS oauth_clients (
        client_id TEXT PRIMARY KEY,
        client_name TEXT NOT NULL,
        redirect_uris TEXT NOT NULL,
        token_endpoint_auth_method TEXT NOT NULL DEFAULT 'none',
        client_secret_hash TEXT,
        grant_types TEXT NOT NULL,
        response_types TEXT NOT NULL,
        scope TEXT NOT NULL DEFAULT 'arnet:read arnet:tasks arnet:workflows',
        created_at INTEGER NOT NULL,
        revoked_at INTEGER
      );

      CREATE TABLE IF NOT EXISTS oauth_consent_requests (
        id TEXT PRIMARY KEY,
        csrf_token TEXT NOT NULL,
        client_id TEXT NOT NULL,
        client_name TEXT NOT NULL,
        redirect_uri TEXT NOT NULL,
        state TEXT NOT NULL,
        scope TEXT NOT NULL,
        code_challenge TEXT NOT NULL,
        code_challenge_method TEXT NOT NULL,
        resource TEXT NOT NULL,
        expires_at INTEGER NOT NULL
      );

      CREATE TABLE IF NOT EXISTS oauth_auth_codes (
        code_hash TEXT PRIMARY KEY,
        client_id TEXT NOT NULL,
        client_name TEXT NOT NULL,
        redirect_uri TEXT NOT NULL,
        scope TEXT NOT NULL,
        code_challenge TEXT NOT NULL,
        resource TEXT NOT NULL,
        expires_at INTEGER NOT NULL,
        used INTEGER NOT NULL DEFAULT 0
      );

      CREATE TABLE IF NOT EXISTS oauth_refresh_tokens (
        token_hash TEXT PRIMARY KEY,
        family_id TEXT NOT NULL,
        client_id TEXT NOT NULL,
        client_name TEXT NOT NULL,
        scope TEXT NOT NULL,
        resource TEXT NOT NULL,
        expires_at INTEGER NOT NULL,
        revoked INTEGER NOT NULL DEFAULT 0
      );

      CREATE INDEX IF NOT EXISTS idx_oauth_refresh_family ON oauth_refresh_tokens(family_id);
      CREATE INDEX IF NOT EXISTS idx_oauth_refresh_client ON oauth_refresh_tokens(client_id);
    `);
  }

  close(): void {
    this.db.close();
  }

  registerClient(input: {
    client_name: string;
    redirect_uris: string[];
    token_endpoint_auth_method: "none" | "client_secret_post" | "client_secret_basic";
    scope: string;
  }): { client: RegisteredClient; plainSecret?: string } {
    const client_id = `arnet_dcr_${randomToken(18)}`;
    const now = Math.floor(Date.now() / 1000);
    let plainSecret: string | undefined;
    let secretHash: string | null = null;
    if (input.token_endpoint_auth_method !== "none") {
      plainSecret = `arnet_sec_${randomToken(24)}`;
      secretHash = sha256Hex(plainSecret);
    }

    const grant_types = ["authorization_code", "refresh_token"];
    const response_types = ["code"];

    const stmt = this.db.prepare(`
      INSERT INTO oauth_clients (
        client_id, client_name, redirect_uris, token_endpoint_auth_method,
        client_secret_hash, grant_types, response_types, scope, created_at, revoked_at
      ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL)
    `);
    stmt.run(
      client_id,
      input.client_name,
      JSON.stringify(input.redirect_uris),
      input.token_endpoint_auth_method,
      secretHash,
      JSON.stringify(grant_types),
      JSON.stringify(response_types),
      input.scope,
      now
    );

    const client: RegisteredClient = {
      client_id,
      client_name: input.client_name,
      redirect_uris: input.redirect_uris,
      token_endpoint_auth_method: input.token_endpoint_auth_method,
      client_secret_hash: secretHash,
      grant_types,
      response_types,
      scope: input.scope,
      created_at: now,
      revoked_at: null,
    };
    return { client, plainSecret };
  }

  getClient(clientId: string): RegisteredClient | null {
    const row = this.db
      .prepare(`SELECT * FROM oauth_clients WHERE client_id = ?`)
      .get(clientId) as Record<string, unknown> | undefined;
    if (!row) return null;
    return {
      client_id: String(row.client_id),
      client_name: String(row.client_name),
      redirect_uris: JSON.parse(String(row.redirect_uris)) as string[],
      token_endpoint_auth_method: String(row.token_endpoint_auth_method) as RegisteredClient["token_endpoint_auth_method"],
      client_secret_hash: row.client_secret_hash ? String(row.client_secret_hash) : null,
      grant_types: JSON.parse(String(row.grant_types)) as string[],
      response_types: JSON.parse(String(row.response_types)) as string[],
      scope: String(row.scope),
      created_at: Number(row.created_at),
      revoked_at: row.revoked_at !== null && row.revoked_at !== undefined ? Number(row.revoked_at) : null,
    };
  }

  countActiveClients(): number {
    const row = this.db
      .prepare(`SELECT COUNT(*) AS cnt FROM oauth_clients WHERE revoked_at IS NULL`)
      .get() as { cnt: number };
    return Number(row.cnt);
  }

  countRecentRegistrations(sinceEpochSec: number): number {
    const row = this.db
      .prepare(`SELECT COUNT(*) AS cnt FROM oauth_clients WHERE created_at >= ?`)
      .get(sinceEpochSec) as { cnt: number };
    return Number(row.cnt);
  }

  verifyClientSecret(client: RegisteredClient, providedSecret: string): boolean {
    if (!client.client_secret_hash) return false;
    return timingSafeEqualStr(sha256Hex(providedSecret), client.client_secret_hash);
  }

  createConsentRequest(input: Omit<PendingConsent, "id" | "csrf_token" | "expires_at">, ttlSeconds = 600): PendingConsent {
    const now = Math.floor(Date.now() / 1000);
    // Clean expired entries
    this.db.prepare(`DELETE FROM oauth_consent_requests WHERE expires_at < ?`).run(now);
    const id = randomToken(24);
    const csrf_token = randomToken(24);
    const expires_at = now + ttlSeconds;
    this.db
      .prepare(`
        INSERT INTO oauth_consent_requests (
          id, csrf_token, client_id, client_name, redirect_uri, state,
          scope, code_challenge, code_challenge_method, resource, expires_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
      `)
      .run(
        id,
        csrf_token,
        input.client_id,
        input.client_name,
        input.redirect_uri,
        input.state,
        input.scope,
        input.code_challenge,
        input.code_challenge_method,
        input.resource,
        expires_at
      );
    return { id, csrf_token, expires_at, ...input };
  }

  consumeConsentRequest(id: string): PendingConsent | null {
    const now = Math.floor(Date.now() / 1000);
    const row = this.db
      .prepare(`SELECT * FROM oauth_consent_requests WHERE id = ?`)
      .get(id) as Record<string, unknown> | undefined;
    if (!row) return null;
    this.db.prepare(`DELETE FROM oauth_consent_requests WHERE id = ?`).run(id);
    if (Number(row.expires_at) < now) return null;
    return {
      id: String(row.id),
      csrf_token: String(row.csrf_token),
      client_id: String(row.client_id),
      client_name: String(row.client_name),
      redirect_uri: String(row.redirect_uri),
      state: String(row.state),
      scope: String(row.scope),
      code_challenge: String(row.code_challenge),
      code_challenge_method: String(row.code_challenge_method),
      resource: String(row.resource),
      expires_at: Number(row.expires_at),
    };
  }

  peekConsentRequest(id: string): PendingConsent | null {
    const now = Math.floor(Date.now() / 1000);
    const row = this.db
      .prepare(`SELECT * FROM oauth_consent_requests WHERE id = ?`)
      .get(id) as Record<string, unknown> | undefined;
    if (!row || Number(row.expires_at) < now) return null;
    return {
      id: String(row.id),
      csrf_token: String(row.csrf_token),
      client_id: String(row.client_id),
      client_name: String(row.client_name),
      redirect_uri: String(row.redirect_uri),
      state: String(row.state),
      scope: String(row.scope),
      code_challenge: String(row.code_challenge),
      code_challenge_method: String(row.code_challenge_method),
      resource: String(row.resource),
      expires_at: Number(row.expires_at),
    };
  }

  createAuthCode(input: Omit<AuthCodeRecord, "code_hash" | "expires_at" | "used">, ttlSeconds = 120): string {
    const now = Math.floor(Date.now() / 1000);
    this.db.prepare(`DELETE FROM oauth_auth_codes WHERE expires_at < ?`).run(now - 60);
    const code = randomToken(32);
    const codeHash = sha256Hex(code);
    this.db
      .prepare(`
        INSERT INTO oauth_auth_codes (
          code_hash, client_id, client_name, redirect_uri, scope,
          code_challenge, resource, expires_at, used
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0)
      `)
      .run(
        codeHash,
        input.client_id,
        input.client_name,
        input.redirect_uri,
        input.scope,
        input.code_challenge,
        input.resource,
        now + ttlSeconds
      );
    return code;
  }

  consumeAuthCode(plainCode: string): AuthCodeRecord | null {
    const codeHash = sha256Hex(plainCode);
    const row = this.db
      .prepare(`SELECT * FROM oauth_auth_codes WHERE code_hash = ?`)
      .get(codeHash) as Record<string, unknown> | undefined;
    if (!row) return null;
    // Mark as used immediately (single-use, even if subsequent PKCE validation fails!)
    this.db.prepare(`UPDATE oauth_auth_codes SET used = 1 WHERE code_hash = ?`).run(codeHash);
    return {
      code_hash: String(row.code_hash),
      client_id: String(row.client_id),
      client_name: String(row.client_name),
      redirect_uri: String(row.redirect_uri),
      scope: String(row.scope),
      code_challenge: String(row.code_challenge),
      resource: String(row.resource),
      expires_at: Number(row.expires_at),
      used: Number(row.used),
    };
  }

  issueRefreshToken(
    input: { client_id: string; client_name: string; scope: string; resource: string; family_id?: string },
    ttlSeconds: number
  ): string {
    const now = Math.floor(Date.now() / 1000);
    const token = `arnet_rt_${randomToken(32)}`;
    const familyId = input.family_id || randomToken(16);
    this.db
      .prepare(`
        INSERT INTO oauth_refresh_tokens (
          token_hash, family_id, client_id, client_name, scope, resource, expires_at, revoked
        ) VALUES (?, ?, ?, ?, ?, ?, ?, 0)
      `)
      .run(
        sha256Hex(token),
        familyId,
        input.client_id,
        input.client_name,
        input.scope,
        input.resource,
        now + ttlSeconds
      );
    return token;
  }

  getRefreshToken(plainToken: string): RefreshTokenRecord | null {
    const row = this.db
      .prepare(`SELECT * FROM oauth_refresh_tokens WHERE token_hash = ?`)
      .get(sha256Hex(plainToken)) as Record<string, unknown> | undefined;
    if (!row) return null;
    return {
      token_hash: String(row.token_hash),
      family_id: String(row.family_id),
      client_id: String(row.client_id),
      client_name: String(row.client_name),
      scope: String(row.scope),
      resource: String(row.resource),
      expires_at: Number(row.expires_at),
      revoked: Number(row.revoked),
    };
  }

  revokeRefreshToken(tokenHash: string): void {
    this.db.prepare(`UPDATE oauth_refresh_tokens SET revoked = 1 WHERE token_hash = ?`).run(tokenHash);
  }

  revokeRefreshFamily(familyId: string): void {
    this.db.prepare(`UPDATE oauth_refresh_tokens SET revoked = 1 WHERE family_id = ?`).run(familyId);
  }
}
