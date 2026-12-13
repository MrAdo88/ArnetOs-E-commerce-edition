import { useCallback, useEffect, useRef, useState } from "react";
import { Gauge } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { ResourceMonitor as Meting, Settings } from "../lib/types";

// Neural FastPath fase 1: geheugen, processor, videokaart en lopend AI-werk. Meten en beslissen doet de kern
// (resourcemonitor.rs); dit scherm toont het en bewaart de instellingen.

const VERVERS_MS = 30_000;
const NIVEAU: Record<string, string> = { normaal: "Normaal", voorzichtig: "Voorzichtig", geen_voorspelling: "Beperkt", opruimen: "Weinig geheugen", nood: "Noodstand" };
const GPU: Record<string, string> = { gezond: "Werkt", uitgevallen: "Uitgevallen", geen: "Geen NVIDIA-kaart gemeten", onbekend: "Onbekend" };
const DREMPELS = ["Normaal boven", "Beperkt onder", "Caches legen onder", "Noodstand onder"];

/** Neural FastPath fase 4: alleen voor lokale AI (Ollama). */
const LOKAAL = [
  ["fastpath_context", "Lokaal model geladen houden", "Standaard uit. Aan = ARNET voorkomt dat je lokale AI-model onnodig opnieuw laadt. Dat kost soms iets meer werkgeheugen. Bij modelkeuze \"auto\" telt de laadtijd mee en kan een model dat je buiten ARNET toevoegt of verwijdert een minuut later opvallen."],
  ["fastpath_wachtrij", "Jouw vraag gaat voor", "Standaard uit. Aan = wacht jij op een lokaal antwoord, dan begint ARNET hooguit twee minuten lang niet aan nieuw achtergrondwerk met AI. Wat al loopt, gaat door."],
] as const;
const GRENZEN = [["fastpath_cache_max", "Hoogstens zoveel antwoorden", 5000], ["fastpath_cache_mb", "Hoogstens zoveel MB", 100], ["fastpath_cache_dagen", "Uitleg blijft zoveel dagen geldig", 30]] as const;

const getal = (n: number, cijfers = 1) => n.toLocaleString("nl-NL", { maximumFractionDigits: cijfers });
const gb = (mb: number | null) => (mb === null ? "onbekend" : `${getal(mb / 1024)} GB`);
const sec = (ms: number) => `${getal(ms / 1000)} s`;
const ms = (us: number) => (us < 100 ? "minder dan 0,1 ms" : `${getal(us / 1000)} ms`);
const deel = (n: number, totaal: number) => `${n} van ${totaal} (${getal((n * 100) / totaal, 0)}%)`;

/** Alleen wat echt gebeurd is: zonder vragen geen percentage. */
function cijferRegels(c: Meting["cijfers"]): [string, string][] {
  const gezocht = c.cache_raak + c.cache_mis;
  const tijden = [c.herkennen_us !== null && `vraag herkennen ${ms(c.herkennen_us)}`, c.sessie_us !== null && `gesprek terughalen ${ms(c.sessie_us)}`].filter(Boolean);
  return [
    ["Zonder AI beantwoord", `${c.vaste_antwoorden + c.cache_raak} (${c.vaste_antwoorden} vaste vragen, ${c.cache_raak} eerdere antwoorden), sinds ARNET startte`],
    ...(gezocht ? [["Eerder antwoord gevonden", deel(c.cache_raak, gezocht)] as [string, string]] : []),
    ...(tijden.length ? [["Laatste keer", tijden.join(", ")] as [string, string]] : []),
    ...(c.klaargezet ? [["Klaargezet en gebruikt", `${deel(c.klaar_gebruikt, c.klaargezet)} gesprekken`] as [string, string]] : []),
  ];
}

export function ResourceMonitor() {
  const { backend, settings, reloadSettings } = useApp();
  const [m, setM] = useState<Meting | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [drempels, setDrempels] = useState<string[] | null>(null);
  const [grenzen, setGrenzen] = useState<Partial<Record<(typeof GRENZEN)[number][0], string>>>({});
  const bezig = useRef(false);

  const meet = useCallback(async () => {
    if (bezig.current) return;
    bezig.current = true;
    try {
      setM(await backend.resourceMonitor());
      setError(null);
    } catch (e) {
      setError(errorText(e));
    } finally {
      bezig.current = false;
    }
  }, [backend]);
  useEffect(() => {
    void meet();
    const t = setInterval(() => document.visibilityState === "visible" && void meet(), VERVERS_MS);
    return () => clearInterval(t);
  }, [meet]);

  const bewaar = async (patch: Partial<Settings>) => {
    setBusy(true);
    try {
      const fresh = await backend.getSettings();
      await backend.patchSettings({ revision: fresh.revision ?? "", ...patch });
      await reloadSettings();
      setDrempels(null);
      setGrenzen({});
      await meet();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  const velden = drempels ?? (settings?.geheugen_drempels_mb ?? m?.drempels_mb ?? []).map(String);
  const a = m?.laatste_antwoord;
  return (
    <section className={`card stack${m?.niveau === "nood" || m?.niveau === "opruimen" ? " warning" : ""}`} role="region" aria-label="Geheugen en snelheid">
      <h2 className="section-title">
        <Gauge size={18} aria-hidden /> Geheugen en snelheid{m?.niveau ? `: ${NIVEAU[m.niveau]}` : ""}
      </h2>
      {error && <p className="error-text">{error}</p>}
      {!m && !error && <p className="muted">Meten…</p>}
      {m && (
        <>
          <p role="status">{m.melding}</p>
          <table className="log-table">
            <tbody>
              <tr><th scope="row">Werkgeheugen vrij</th><td>{m.ram_vrij_mb === null ? "onbekend" : `${gb(m.ram_vrij_mb)} van ${gb(m.ram_totaal_mb)}`}</td></tr>
              <tr><th scope="row">Processor</th><td>{m.cpu_pct === null ? "onbekend" : `${m.cpu_pct}% bezet`}</td></tr>
              <tr>
                <th scope="row">Videokaart</th>
                <td>
                  {m.gpu.naam ? `${m.gpu.naam}: ` : ""}{GPU[m.gpu.status]}
                  {m.gpu.status === "gezond" && `, ${gb(m.gpu.vram_vrij_mb)} van ${gb(m.gpu.vram_totaal_mb)} videogeheugen vrij`}
                  {m.gpu.status === "gezond" && m.gpu.belasting_pct !== null && `, ${m.gpu.belasting_pct}% bezet`}
                  {m.alleen_processor && <span className="muted block">Videokaartbeveiliging actief: lokale AI gebruikt alleen de processor.</span>}
                  {m.gpu.status !== "gezond" && <span className="muted block">{m.gpu.uitleg}</span>}
                </td>
              </tr>
              <tr>
                <th scope="row">Geladen AI-model</th>
                <td>{m.modellen === null ? "onbekend (Ollama antwoordt niet)" : m.modellen.length === 0 ? "geen" : m.modellen.map((x) => `${x.name} (${gb(x.size_mb)}, waarvan ${gb(x.vram_mb)} videogeheugen volgens Ollama)`).join(", ")}</td>
              </tr>
              <tr><th scope="row">Eigen caches</th><td>{getal(m.cache_bytes / 1024 / 1024)} MB</td></tr>
              <tr><th scope="row">Snelle opslag</th><td>{m.opslag.antwoorden} antwoorden ({m.opslag.treffers} keer hergebruikt), {m.opslag.sessies} sessies, {getal(m.opslag.bytes / 1024 / 1024)} MB op de schijf</td></tr>
              {cijferRegels(m.cijfers).map(([naam, tekst]) => <tr key={naam}><th scope="row">{naam}</th><td>{tekst}</td></tr>)}
              <tr><th scope="row">Lokale AI-vragen nu</th><td>{m.inferentie_actief}</td></tr>
              <tr><th scope="row">Achtergrondwerk</th><td>{m.achtergrond_bezig} bezig, {m.achtergrond_wachtrij} in de wachtrij</td></tr>
              {a && (
                <tr>
                  <th scope="row">Laatste lokale antwoord</th>
                  <td>
                    {a.model}: laden {sec(a.laden_ms)}, vraag lezen {sec(a.prompt_ms)}, schrijven {sec(a.schrijven_ms)}
                    {a.schrijven_ms > 0 && ` (${getal((a.schrijf_tokens * 1000) / a.schrijven_ms)} woorddelen per seconde)`}
                    {a.eerste_token_ms !== null && `, eerste woord na ${sec(a.eerste_token_ms)}`}
                  </td>
                </tr>
              )}
            </tbody>
          </table>
          <button className="btn ghost" onClick={() => void meet()}>Opnieuw meten</button>
          <label className="toggle">
            <input type="checkbox" disabled={busy} checked={!!settings?.geheugen_bescherming} onChange={(e) => void bewaar({ geheugen_bescherming: e.target.checked })} />
            <span><strong>Geheugenbescherming</strong>
              <span className="muted block">Standaard uit. Aan = bij weinig vrij geheugen leegt ARNET zijn eigen caches. In de noodstand wacht achtergrondwerk waarvoor een lokaal AI-model geladen moet worden. Jouw eigen vragen gaan altijd door.</span>
            </span>
          </label>
          <label className="toggle">
            <input type="checkbox" disabled={busy} checked={!!settings?.gpu_beveiliging} onChange={(e) => void bewaar({ gpu_beveiliging: e.target.checked })} />
            <span><strong>Videokaartbeveiliging</strong>
              <span className="muted block">Standaard uit. Aan = is je NVIDIA-kaart uitgevallen of heeft hij minder dan 4 GB geheugen, dan laat ARNET Ollama alleen de processor gebruiken. Dat voorkomt vastlopende antwoorden. De eerste vraag na omzetten duurt langer, omdat het model opnieuw laadt.</span>
            </span>
          </label>
          <label className="toggle">
            <input type="checkbox" disabled={busy} checked={!!settings?.fastpath_sessie} onChange={(e) => void bewaar({ fastpath_sessie: e.target.checked })} />
            <span><strong>Sessiegeheugen</strong>
              <span className="muted block">Standaard uit. Aan = open je een gesprek opnieuw, ook na een herstart, dan toont ARNET waar jullie waren en weet ARIA nog welke bestanden en links ze het laatst vond. Een oude bevestiging of goedkeuring komt nooit terug.</span>
            </span>
          </label>
          <label className="toggle">
            <input type="checkbox" disabled={busy} checked={!!settings?.fastpath_cache} onChange={(e) => void bewaar({ fastpath_cache: e.target.checked })} />
            <span><strong>Antwoorden hergebruiken</strong>
              <span className="muted block">Standaard uit. Aan = stel je dezelfde algemene vraag opnieuw (zoals &quot;wat is SEO?&quot;), dan geeft ARNET het eerdere antwoord meteen, zonder AI. Nooit voor cijfers, je eigen gegevens, nieuws of prijzen. Wil je een nieuw antwoord, kies dan &quot;Opnieuw genereren&quot; bij het bericht.</span>
            </span>
          </label>
          <label className="toggle">
            <input type="checkbox" disabled={busy} checked={!!settings?.fastpath_router} onChange={(e) => void bewaar({ fastpath_router: e.target.checked })} />
            <span><strong>Vaste vragen zonder AI</strong>
              <span className="muted block">Standaard uit. Aan = een duidelijke vraag over je eigen stand (zoals &quot;hoeveel omzet heb ik vandaag?&quot;) beantwoordt ARNET meteen zelf, uit je eigen gegevens. Bij twijfel, een open vraag of een opdracht gaat het gewoon naar de AI. Wil je toch de AI, kies dan &quot;Opnieuw genereren&quot; bij het bericht.</span>
            </span>
          </label>
          {settings?.fastpath_sessie && (
            <label className="toggle">
              <input type="checkbox" disabled={busy} checked={!!settings.fastpath_voorspelling} onChange={(e) => void bewaar({ fastpath_voorspelling: e.target.checked })} />
              <span><strong>Laatste gesprekken klaarzetten</strong>
                <span className="muted block">Standaard uit. Aan = als er genoeg geheugen vrij is en er geen lokale AI-vraag loopt, maakt ARNET alvast het overzicht van je laatste tien gesprekken. Zonder AI en alleen op deze computer.</span>
              </span>
            </label>
          )}
          {LOKAAL.map(([veld, naam, uitleg]) => (
            <label className="toggle" key={veld}>
              <input type="checkbox" disabled={busy} checked={!!settings?.[veld]} onChange={(e) => void bewaar({ [veld]: e.target.checked })} />
              <span><strong>{naam}</strong>
                <span className="muted block">{uitleg}</span>
              </span>
            </label>
          ))}
          {settings?.fastpath_cache && (
            <details>
              <summary>Grenzen van hergebruikte antwoorden</summary>
              <div className="stack">
                {GRENZEN.map(([veld, naam, max]) => (
                  <label className="field" key={veld}>
                    <span>{naam}</span>
                    <input type="number" min={1} max={max} value={grenzen[veld] ?? String(settings[veld] ?? "")} onChange={(e) => setGrenzen({ ...grenzen, [veld]: e.target.value })} />
                  </label>
                ))}
                <button className="btn" disabled={busy || Object.values(grenzen).length === 0 || Object.values(grenzen).some((v) => !/^\d{1,4}$/.test(v))} onClick={() => void bewaar(Object.fromEntries(Object.entries(grenzen).map(([k, v]) => [k, Number(v)])))}>Grenzen opslaan</button>
                <button className="btn ghost" disabled={busy} onClick={() => void backend.antwoordcacheLegen().then(meet, (e) => setError(errorText(e)))}>Bewaarde antwoorden wissen</button>
              </div>
            </details>
          )}
          <details>
            <summary>Drempels aanpassen (MB vrij werkgeheugen)</summary>
            <div className="stack">
              {DREMPELS.map((naam, i) => (
                <label className="field" key={naam}>
                  <span>{naam}</span>
                  <input type="number" min={256} value={velden[i] ?? ""} onChange={(e) => setDrempels(velden.map((v, j) => (j === i ? e.target.value : v)))} />
                </label>
              ))}
              <button className="btn" disabled={busy || !drempels || velden.some((v) => !/^\d{1,6}$/.test(v))} onClick={() => void bewaar({ geheugen_drempels_mb: velden.map(Number) as [number, number, number, number] })}>Drempels opslaan</button>
            </div>
          </details>
        </>
      )}
    </section>
  );
}
