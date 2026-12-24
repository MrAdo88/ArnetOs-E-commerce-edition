import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import dotenv from "dotenv";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
export const APP_ROOT = path.resolve(__dirname, "..");
export const REPO_ROOT = path.resolve(APP_ROOT, "..", "..");

export interface ServerConfig {
  port: number;
  host: string;
  publicBaseUrl: string;
  oauthClientId: string;
  oauthClientSecret: string;
  adminPassword: string;
  jwtSecret: string;
  devBearerToken: string;
  allowedRedirectUris: string[];
  allowedRedirectHosts: string[];
  oauthDbPath: string;
  arnetDataDir: string;
  arnetConfigDir: string;
  arnetWorkflowsJson: string;
  arnetCoreHttpUrl: string;
  accessTokenTtlSeconds: number;
  refreshTokenTtlSeconds: number;
  sessionIdleTtlMs: number;
}

function defaultArnetDirs(): { configDir: string; dataDir: string } {
  const home = os.homedir();
  if (process.platform === "win32") {
    const appData = process.env.APPDATA || path.join(home, "AppData", "Roaming");
    const dir = path.join(appData, "arnet-os");
    return { configDir: dir, dataDir: dir };
  }
  if (process.platform === "darwin") {
    const dir = path.join(home, "Library", "Application Support", "arnet-os");
    return { configDir: dir, dataDir: dir };
  }
  const configBase = process.env.XDG_CONFIG_HOME || path.join(home, ".config");
  const dataBase = process.env.XDG_DATA_HOME || path.join(home, ".local", "share");
  return {
    configDir: path.join(configBase, "arnet-os"),
    dataDir: path.join(dataBase, "arnet-os"),
  };
}

function parseCsv(value: string | undefined): string[] {
  if (!value) return [];
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

export function normalizeBaseUrl(raw: string): string {
  return raw.trim().replace(/\/+$/, "");
}

export function loadConfig(envOverrides?: Record<string, string | undefined>): ServerConfig {
  // Load .env from apps/mcp-server/.env first, then repo root .env as fallback
  const localEnv = path.join(APP_ROOT, ".env");
  const rootEnv = path.join(REPO_ROOT, ".env");
  if (!envOverrides) {
    if (fs.existsSync(localEnv)) {
      dotenv.config({ path: localEnv });
    } else if (fs.existsSync(rootEnv)) {
      dotenv.config({ path: rootEnv });
    }
  }

  const env = envOverrides ? { ...process.env, ...envOverrides } : process.env;
  const port = Number.parseInt(env.MCP_PORT || "8787", 10);
  if (!Number.isFinite(port) || port < 0 || port > 65535) {
    throw new Error(`Invalid MCP_PORT: ${env.MCP_PORT}`);
  }

  const host = (env.MCP_HOST || "127.0.0.1").trim();
  const publicBaseUrl = normalizeBaseUrl(
    env.PUBLIC_BASE_URL || `http://127.0.0.1:${port === 0 ? 8787 : port}`
  );

  const defaults = defaultArnetDirs();
  const arnetDataDir = (env.ARNETOS_DATA_DIR || defaults.dataDir).trim();
  const arnetConfigDir = (env.ARNETOS_CONFIG_DIR || env.ARNETOS_DATA_DIR || defaults.configDir).trim();
  const arnetWorkflowsJson = (
    env.ARNETOS_WORKFLOWS_JSON || path.join(REPO_ROOT, "crates", "arnet-core", "data", "werkstromen.json")
  ).trim();

  const oauthDbPath = (env.OAUTH_DB_PATH || path.join(APP_ROOT, "data", "oauth.db")).trim();

  const jwtSecret = (env.JWT_SECRET || "").trim() || crypto.randomBytes(32).toString("hex");
  const adminPassword = (env.ARNETOS_ADMIN_PASSWORD || "").trim();

  return {
    port,
    host,
    publicBaseUrl,
    oauthClientId: (env.OAUTH_CLIENT_ID || "").trim(),
    oauthClientSecret: (env.OAUTH_CLIENT_SECRET || "").trim(),
    adminPassword,
    jwtSecret,
    devBearerToken: (env.MCP_DEV_BEARER_TOKEN || "").trim(),
    allowedRedirectUris: parseCsv(env.OAUTH_ALLOWED_REDIRECT_URIS),
    allowedRedirectHosts: parseCsv(env.OAUTH_ALLOWED_REDIRECT_HOSTS).map((h) => h.toLowerCase()),
    oauthDbPath,
    arnetDataDir,
    arnetConfigDir,
    arnetWorkflowsJson,
    arnetCoreHttpUrl: normalizeBaseUrl(env.ARNET_CORE_HTTP_URL || "http://127.0.0.1:8765"),
    accessTokenTtlSeconds: Number.parseInt(env.OAUTH_ACCESS_TOKEN_TTL || "3600", 10) || 3600,
    refreshTokenTtlSeconds: Number.parseInt(env.OAUTH_REFRESH_TOKEN_TTL || String(30 * 24 * 3600), 10) || 30 * 24 * 3600,
    sessionIdleTtlMs: (Number.parseInt(env.MCP_SESSION_IDLE_MINUTES || "60", 10) || 60) * 60_000,
  };
}
