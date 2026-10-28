# ARNET Command Center

Desktop-app (Tauri 2 + React/TypeScript) en het welkomstscherm van ARNET OS.

## Opbouw

| Deel | Wat |
|---|---|
| `src/` | Interface (React). `lib/api.ts` praat met de Rust-kant; buiten Tauri de nep-backend uit `lib/mock.ts`. Gedeelde rekenregels in `lib/rules.ts`. |
| `src/lib/demo.ts` | Voorbeeldcijfers voor de demo-modus — **geen echte gegevens**. |
| `src-tauri/src/store.rs` | Instellingen, noodstop en actielogboek (bestanden per gebruiker). |
| `src-tauri/src/secrets.rs` | API-sleutels in de systeem-keyring (Secret Service). |
| `src-tauri/src/net.rs` | Verbindingstests voor Ollama en Supabase (alleen lezen). |

## Bestanden per gebruiker

| Bestand | Inhoud |
|---|---|
| `~/.config/arnet-os/instellingen.json` | AI-aanbieder, Ollama-adres, Supabase-adres, demo-modus. **Geen sleutels.** |
| `~/.config/arnet-os/noodstop.json` | `{"active": true/false, "since", "reason"}` — de agent-runtime moet dit vóór elke actie lezen. |
| `~/.local/share/arnet-os/actielogboek.jsonl` | Eén JSON-regel per actie: `time`, `actor`, `action`, `detail`. Alleen toevoegen. |

API-sleutels staan in de keyring onder service `arnet-os` met de namen `openai_api_key`,
`anthropic_api_key` en `supabase_anon_key`. De interface kan ze opslaan en verwijderen,
maar nooit uitlezen.

## Ontwikkelen

```sh
npm ci
npm run dev          # interface in de browser (nep-backend), http://localhost:1420
npx tauri dev        # echte app met Rust-kant
npm test             # interfacetests
npm run typecheck
(cd src-tauri && cargo test)   # Rust-tests
./build-deb.sh       # alles testen + .deb bouwen + klaarzetten voor de ISO
```

Keyring-test (vereist een Secret Service, bijv. GNOME Keyring):

```sh
dbus-run-session -- sh -c 'echo test | gnome-keyring-daemon --unlock --components=secrets && cd src-tauri && cargo test -- --ignored'
```
