# Eigen SearXNG-zoekinstantie voor ARNET / ARIA

Met een eigen lokale **SearXNG** kan ARIA onbeperkt en privé op internet zoeken zonder betaalde API-sleutel.

## Starten in 2 stappen (Docker Desktop of Podman)

1. Maak een eenmalig willekeurig geheim aan en start SearXNG in deze map (`tools/searxng`):

   **Windows (PowerShell):**
   ```powershell
   $env:ARNET_SEARXNG_SECRET = -join ((1..32) | ForEach-Object { "{0:x2}" -f (Get-Random -Max 256) })
   docker compose up -d
   ```

   **macOS / Linux:**
   ```sh
   export ARNET_SEARXNG_SECRET=$(openssl rand -hex 32)
   docker compose up -d
   ```

2. Open in **ARNET Command Center** → **Instellingen** → **ARIA-acties** → **Zoeken op internet**:
   - Vul bij **Eigen SearXNG-adres** in: `http://127.0.0.1:8888`
   - Klik op **Test SearXNG** om te controleren of JSON-zoeken werkt.

## Veiligheid

- SearXNG luistert standaard alleen op `127.0.0.1:8888` (alleen deze computer).
- Wil je een eigen externe SearXNG-server gebruiken? ARNET accepteert buiten `localhost`/`127.0.0.1` alleen `https://`-adressen.
- Voor eigen servers met een andere `settings.yml`: zorg dat `json` onder `search.formats` staat, anders weigert SearXNG zoekverzoeken van ARIA met foutcode 403.
