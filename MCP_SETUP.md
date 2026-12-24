# ArnetOS Remote MCP — Installatie & Koppeling

De ArnetOS Remote MCP-server staat in [`apps/mcp-server/`](apps/mcp-server/) en biedt **Streamable HTTP** (`/mcp`) met **OAuth 2.1 + PKCE (`S256`)**, zowel via **Dynamic Client Registration (`POST /register`)** als via een **statische OAuth Client ID & Secret**. Hierdoor werkt dezelfde server zonder aanpassingen met **Gemini**, **Claude** en **ChatGPT**.

---

## 1. Configureren & starten

```powershell
cd apps\mcp-server
Copy-Item .env.example .env
```

Vul in `apps\mcp-server\.env` minimaal deze waarden in:

| Variabele | Beschrijving |
|---|---|
| `MCP_PORT` | Lokale poort (standaard `8787`) |
| `PUBLIC_BASE_URL` | Je publieke HTTPS-domein zonder trailing slash, bijv. `https://mcp.jouw-domein.nl` |
| `OAUTH_CLIENT_ID` | Zelfgekozen client-ID voor statische OAuth (bijv. `arnetos-connector`) |
| `OAUTH_CLIENT_SECRET` | Lange willekeurige geheime sleutel |
| `ARNETOS_ADMIN_PASSWORD` | Jouw eigen admin-wachtwoord of PIN voor het consent-scherm op `/oauth/authorize` |
| `JWT_SECRET` | Willekeurige sleutel van minimaal 32 tekens voor het ondertekenen van access tokens |

Bouwen en starten:

```powershell
npm install
npm run build
npm start
```

Snelle lokale controle:

```powershell
Invoke-RestMethod http://127.0.0.1:8787/health
```

---

## 2. Publiek bereikbaar maken op HTTPS (Cloudflare Tunnel — gratis)

Installeer `cloudflared` (eenmalig op Windows):

```powershell
winget install --id Cloudflare.cloudflared
```

### Optie A — Vast eigen domein (aanbevolen voor blijvende connectors)

```powershell
cloudflared tunnel login
cloudflared tunnel create arnetos-mcp
cloudflared tunnel route dns arnetos-mcp mcp.jouw-domein.nl
```

Kopieer `apps\mcp-server\cloudflared.config.yml.example` naar `apps\mcp-server\cloudflared.config.yml`, vul je tunnel-UUID en credentials-pad in, zet `PUBLIC_BASE_URL=https://mcp.jouw-domein.nl` in `.env`, en start alles samen met:

```powershell
cd apps\mcp-server
.\scripts\start-tunnel.ps1 -Mode named
```

### Optie B — Snel testen zonder account (Quick Tunnel)

```powershell
cd apps\mcp-server
.\scripts\start-tunnel.ps1 -Mode quick
```

Let op: neem de getoonde `https://<naam>.trycloudflare.com` over in `PUBLIC_BASE_URL` in `.env` en herstart de MCP-server (zodat `/.well-known/oauth-protected-resource` en `WWW-Authenticate` exact die URL teruggeven).

---

## 3. Exacte velden per AI-platform

Vervang `<jouw-domein>` steeds door jouw publieke domein (bijv. `mcp.jouw-domein.nl`).

### 1. Gemini (`gemini.google.com/customize/connectors` → `+ Custom`)

| Veld | Waarde |
|---|---|
| **Connector Name** | `ArnetOS` |
| **MCP Server URL** | `https://<jouw-domein>/mcp` |
| **Authentication** | `OAuth` |
| **Client ID** | *(waarde van `OAUTH_CLIENT_ID` uit `.env`)* |
| **Client Secret** | *(waarde van `OAUTH_CLIENT_SECRET` uit `.env`)* |
| **Authorization URL** *(indien gevraagd)* | `https://<jouw-domein>/oauth/authorize` |
| **Token URL** *(indien gevraagd)* | `https://<jouw-domein>/oauth/token` |
| **Scope** *(optioneel)* | `arnet:read arnet:tasks arnet:workflows` |

Klik op verbinden → log in met je `ARNETOS_ADMIN_PASSWORD` → klik **Toestaan**.

---

### 2. Claude (`Settings` → `Connectors` → `Add custom connector`)

| Veld | Waarde |
|---|---|
| **Name** | `ArnetOS` |
| **Remote MCP server URL** | `https://<jouw-domein>/mcp` |
| **OAuth Client ID** *(Advanced, optioneel)* | Leeg laten voor automatische DCR (`POST /register`), **of** vul `OAUTH_CLIENT_ID` in |
| **OAuth Client Secret** *(Advanced, optioneel)* | Leeg laten bij DCR, **of** vul `OAUTH_CLIENT_SECRET` in |

Klik **Add** → **Connect** → voer je `ARNETOS_ADMIN_PASSWORD` in op het consent-scherm → klik **Toestaan**.

**Claude Code (CLI):**

```powershell
claude mcp add --transport http arnetos https://<jouw-domein>/mcp
```

*(Of lokaal testen met optionele `MCP_DEV_BEARER_TOKEN`:)*

```powershell
claude mcp add --transport http arnetos http://127.0.0.1:8787/mcp --header "Authorization: Bearer <MCP_DEV_BEARER_TOKEN>"
```

---

### 3. ChatGPT (`Settings` → `Connectors` / `Developer Mode` → `Create`)

1. Zet in ChatGPT onder **Settings → Connectors → Advanced** eerst **Developer Mode** aan (indien nog niet actief).
2. Klik op **Create** (nieuwe connector):

| Veld | Waarde |
|---|---|
| **Name** | `ArnetOS` |
| **Description** | `ArnetOS workflows, agents, logs en bedrijfsdata` |
| **MCP Server URL** | `https://<jouw-domein>/mcp` |
| **Authentication** | `OAuth` |
| **OAuth Client ID / Secret** *(alleen als handmatig gevraagd)* | Standaard leeg (ChatGPT gebruikt automatisch DCR via `POST /register`), of vul `OAUTH_CLIENT_ID` + `OAUTH_CLIENT_SECRET` in |

3. Klik **Create / Connect** → voer je `ARNETOS_ADMIN_PASSWORD` in op `/oauth/authorize` → klik **Toestaan**.

---

## 4. Geautomatiseerde verificatie

Draai de end-to-end verificatie (test discovery, CORS, 401 challenge, DCR + PKCE, statische OAuth + PKCE, sessiebeheer, stateless/restart recovery en echte MCP tool-calls op een geïsoleerde testdatabase):

```powershell
cd apps\mcp-server
npm run build
npm run verify
```
