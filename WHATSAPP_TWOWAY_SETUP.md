# WhatsApp Tweerichtingskoppeling met ARIA — Setup Handleiding

Met deze koppeling kun je via WhatsApp rechtstreeks met **ARIA** chatten, vragen stellen over je ArnetOS-gegevens, direct reageren op proactieve meldingen en (na expliciete `JA`-bevestiging) ArnetOS-opdrachten laten uitvoeren.

De koppeling bouwt direct voort op de bestaande **Meta WhatsApp Business Cloud API** (`crates/arnet-core/src/whatsapp.rs`), ARIA's gedeelde brein (`crates/arnet-core/src/assistent.rs`), en de bestaande HTTP/Cloudflare Tunnel-infrastructuur.

---

## 1. Benodigde `.env`-instellingen

Kopieer `apps/mcp-server/.env.example` naar `apps/mcp-server/.env` (of vul je bestaande `.env` aan) en stel deze variabelen in (je mag de 4 Meta-geheimen ook opslaan in de ArnetOS systeem-keyring):

```env
# Lokale ArnetOS-kern voor /webhooks/whatsapp
ARNET_CORE_HTTP_URL=http://127.0.0.1:8765
WHATSAPP_WEBHOOK_ENABLED=1
WHATSAPP_WEBHOOK_PORT=8765

# Strikte afzender-whitelist (alleen deze nummers mogen met ARIA praten, E.164-formaat)
WHATSAPP_ALLOWED_NUMBERS=+31612345678

# Meta WhatsApp Business Cloud API
WHATSAPP_VERIFY_TOKEN=<kies-een-lange-willekeurige-tekst>
WHATSAPP_APP_SECRET=<Meta App Dashboard -> Instellingen -> Basis -> App-geheim>
WHATSAPP_ACCESS_TOKEN=<Meta System User permanente toegangstoken>
WHATSAPP_PHONE_NUMBER_ID=<Meta WhatsApp -> API-configuratie -> Phone number ID>

# Optioneel: eigen zakelijke WhatsApp-nummer (echo-preventie)
# WHATSAPP_BUSINESS_PHONE=+31201234567

# Bevestigings-TTL & beveiliging
ARIA_CONFIRMATION_TTL_SECONDS=300
WHATSAPP_RATE_LIMIT_MAX=12
WHATSAPP_RATE_LIMIT_WINDOW_SECONDS=60
WHATSAPP_STATUS_UPDATE_DELAY_MS=3500
```

> **Tip voor PowerShell (random verify-token genereren):**
> ```powershell
> [Convert]::ToBase64String((1..32 | ForEach-Object { Get-Random -Max 256 })) -replace '[+/=]',''
> ```

> **Belangrijk:** Zet `WHATSAPP_ALLOWED_NUMBERS`, `WHATSAPP_VERIFY_TOKEN`, `WHATSAPP_APP_SECRET`, `WHATSAPP_ACCESS_TOKEN` en `WHATSAPP_PHONE_NUMBER_ID` ook beschikbaar in de PowerShell-sessie (of Windows gebruikers-omgevingsvariabelen / ArnetOS-keyring) waarin ARNET Desktop of `arnet-agentd` draait!

---

## 2. ArnetOS + Cloudflare Tunnel starten op Windows (PowerShell)

### Stap A — Installeer `cloudflared` (eenmalig)
```powershell
winget install --id Cloudflare.cloudflared
```

### Stap B — Start de ArnetOS WhatsApp-webhook (kies optie 1 of 2)

**Optie 1 — Via ARNET Desktop (aanbevolen):**
Zet `WHATSAPP_WEBHOOK_ENABLED=1` (en de variabelen uit stap 1) in je omgeving en start ARNET Desktop. De lokale HTTP-server luistert dan automatisch op `http://127.0.0.1:8765/webhooks/whatsapp`.

**Optie 2 — Headless via `arnet-agentd` (zonder GUI):**
```powershell
# Laad eerst de variabelen uit apps/mcp-server/.env in je huidige PowerShell-sessie
Get-Content ".\apps\mcp-server\.env" | Where-Object { $_ -match '^\s*[^#]\S+=' } | ForEach-Object {
    $k, $v = $_ -split '=', 2
    [System.Environment]::SetEnvironmentVariable($k.Trim(), $v.Trim(), "Process")
}

# Start de agent-runtime met ingebouwde WhatsApp-webhook op poort 8765
cargo run --manifest-path runtime\Cargo.toml -- --whatsapp-webhook 8765
```

### Stap C — Publiceer met Cloudflare Tunnel (`cloudflared`)

**Via de bestaande Remote MCP-server + vaste Cloudflare Tunnel (aanbevolen, 1 tunnel voor MCP én WhatsApp):**
`apps/mcp-server` proxyt `/webhooks/whatsapp` (inclusief ruwe JSON-body en `X-Hub-Signature-256`) direct naar `http://127.0.0.1:8765/webhooks/whatsapp`.
```powershell
cd apps\mcp-server
# Eenmalig voor een vast domein:
cloudflared tunnel login
cloudflared tunnel create arnetos-mcp
cloudflared tunnel route dns arnetos-mcp mcp.jouw-domein.nl
# Kopieer cloudflared.config.yml.example -> cloudflared.config.yml en vul je Tunnel UUID in.

# Start zowel MCP-server (poort 8787) als Cloudflare Tunnel:
.\scripts\start-tunnel.ps1 -Mode named -ConfigPath .\cloudflared.config.yml
```

**Snel testen zonder eigen domein (Quick Tunnel rechtstreeks naar poort 8765):**
```powershell
cloudflared tunnel --url http://127.0.0.1:8765
```
Gebruik de getoonde `https://<random>.trycloudflare.com/webhooks/whatsapp` tijdelijk in Meta (let op: een Quick Tunnel-URL verandert na elke herstart; voor permanent gebruik kies je `-Mode named`).

---

## 3. Meta Developer Portal configureren

1. Ga naar [Meta for Developers](https://developers.facebook.com/) → jouw **WhatsApp Business App**.
2. Open **WhatsApp → Configuratie (Configuration)** → klik bij **Webhook** op **Bewerken (Edit)**:
   - **Callback-URL:** `https://mcp.jouw-domein.nl/webhooks/whatsapp` (of je Quick Tunnel URL + `/webhooks/whatsapp`)
   - **Verificatietoken (Verify token):** exact dezelfde waarde als `WHATSAPP_VERIFY_TOKEN`
3. Klik op **Verifiëren en opslaan (Verify and save)** — ArnetOS beantwoordt de `GET`-challenge direct met HTTP `200 OK`.
4. Klik onder **Webhook-velden (Webhook fields)** op **Beheren (Manage)** en zet **messages** op **Geabonneerd (Subscribed)**.

---

## 4. Gebruik op WhatsApp

| Type bericht | Gedrag |
|---|---|
| **Vragen (read-only)** | Direct beantwoord op basis van echte ArnetOS-cijfers, logs en jouw conversatiegeschiedenis (laatste 20 berichten). |
| **Reactie op proactieve melding** | Elke melding van de Executive Assistant/ARIA wordt opgeslagen in dezelfde sessie. Stuur direct *"wat bedoel je daarmee?"* of *"los dit maar op"*. |
| **Uitvoerende / wijzigende opdracht** | ARIA voert nooit blind uit: je krijgt eerst een korte samenvatting en bevestigt binnen 5 minuten met **`JA`** (of `ok`, `bevestig`, `doen`) of **`NEE`**. |
| **`/status`** | Toont noodstop-status, runtime-hartslag, lopende werkstromen en wachtende goedkeuringen. |
| **`/nieuw`** of **`/reset`** | Start een schone conversatiecontext en wist openstaande bevestigingen. |
| **`/annuleer`** | Annuleert een wachtende bevestiging direct. |

---

## 5. Beveiliging in het kort

- **Fail-closed whitelist:** Alleen nummers in `WHATSAPP_ALLOWED_NUMBERS` (E.164) krijgen antwoord. Onbekende nummers, groepschats en status-broadcasts worden stilzwijgend genegeerd (wel gelogd als `ignored` met gemaskeerd nummer).
- **HMAC-SHA256 validatie:** Elke `POST` wordt in constante tijd gecontroleerd via `X-Hub-Signature-256` met `WHATSAPP_APP_SECRET`.
- **Directe `200 OK` + deduplicatie:** Meta ontvangt binnen milliseconden `200 OK`; `message_id`'s worden 24 uur ontdubbeld in `whatsapp_dedup`.
- **Noodstop & rate-limiting:** De centrale ArnetOS-noodstop blokkeert alle uitvoeringen en verzendingen direct; per afzender geldt basis rate-limiting.
