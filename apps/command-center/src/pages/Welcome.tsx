import { useEffect, useState } from "react";
import { ShieldCheck, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { AiProvider, EditionOptions, QuickResult, QuickTask, Settings } from "../lib/types";

// Welkomstwizard (B69, Sintra-benchmark fase 1): alleen voor nieuwe gebruikers (welcome_done = false),
// elke stap over te slaan. Hij stelt alleen gewone instellingen in; sleutels gaan nooit via de wizard
// maar via Instellingen (keyring). Na "Klaar" of "Overslaan" komt hij niet meer terug.

const STEPS = ["Je bedrijf", "AI kiezen", "Webshop", "Eerste resultaat", "Veilig werken"];

const AI_CHOICES: { id: AiProvider | "later"; label: string; help: string }[] = [
  { id: "ollama", label: "Gratis op deze computer (Ollama)", help: "Je gegevens blijven op je computer. Installeer Ollama via Instellingen → AI." },
  { id: "anthropic", label: "Claude (betaald, per gebruik)", help: "Je API-sleutel vul je daarna veilig in bij Instellingen → Sleutels; nooit hier of in een chat." },
  { id: "openai", label: "OpenAI (betaald, per gebruik)", help: "Je API-sleutel vul je daarna veilig in bij Instellingen → Sleutels; nooit hier of in een chat." },
  { id: "later", label: "Later kiezen", help: "ARNET werkt dan in demo-modus met voorbeeldteksten." },
];

export function Welcome({ settings }: { settings: Settings }) {
  const { backend, edition, setEdition, reloadSettings, navigate } = useApp();
  const [step, setStep] = useState(0);
  const [company, setCompany] = useState(settings.company_name);
  const [ai, setAi] = useState<AiProvider | "later">(settings.ai_provider);
  const [shop, setShop] = useState(settings.shopify_shop);
  const [simple, setSimple] = useState(settings.simple_view);
  const [options, setOptions] = useState<EditionOptions | null>(null);
  const [tasks, setTasks] = useState<QuickTask[]>([]);
  const [agentIds, setAgentIds] = useState<string[]>([]);
  const [briefing, setBriefing] = useState<QuickResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasShop = edition?.pages.includes("webshop") ?? true;

  useEffect(() => {
    backend.editionOptions().then(setOptions).catch(() => setOptions(null));
    backend.quickTasks().then(setTasks).catch(() => setTasks([]));
    backend
      .listAgents()
      .then((a) => setAgentIds(a.map((x) => x.id)))
      .catch(() => setAgentIds([]));
  }, [backend]);

  // Alles wat in de wizard is ingevuld, plus "gezien"; ook bij overslaan (dan blijft de rest zoals het was).
  const finish = async (skipped: boolean) => {
    setBusy(true);
    setError(null);
    try {
      const patch: Partial<Settings> = skipped
        ? { welcome_done: true }
        : { company_name: company.trim(), ai_provider: ai === "later" ? settings.ai_provider : ai, shopify_shop: shop.trim(), simple_view: simple, welcome_done: true };
      await backend.patchSettings({ ...patch, revision: settings.revision ?? "" });
      await reloadSettings();
      navigate("dashboard");
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };

  const chooseEdition = async (id: string) => {
    try {
      setEdition(await backend.editionChoose(id));
    } catch (e) {
      setError(errorText(e));
    }
  };

  const makeBriefing = async () => {
    setBusy(true);
    setError(null);
    try {
      setBriefing(await backend.quickRun("dagbriefing", {}));
    } catch (e) {
      setError(`${errorText(e)} — Geen probleem: je kunt dit later doen bij Agents → Kant-en-klare taken.`);
    } finally {
      setBusy(false);
    }
  };

  const suggestions = tasks.filter((t) => t.benchmark && t.id !== "dagbriefing" && agentIds.includes(t.agent_id)).slice(0, 3);
  const aiHelp = AI_CHOICES.find((c) => c.id === ai)?.help;

  return (
    <section className="card stack" role="dialog" aria-label="Welkom bij ARNET">
      <div className="row between">
        <h2 className="section-title">
          <Sparkles size={18} aria-hidden /> Welkom bij ARNET
        </h2>
        <button className="btn ghost" disabled={busy} onClick={() => void finish(true)}>
          Overslaan
        </button>
      </div>
      <p className="muted">
        Stap {step + 1} van {STEPS.length}: <strong>{STEPS[step]}</strong>. Duurt ongeveer 2 minuten; alles is later te wijzigen bij Instellingen.
      </p>

      {step === 0 && (
        <div className="stack">
          <label className="field">
            <span>Naam van je bedrijf</span>
            <input aria-label="Naam van je bedrijf" placeholder="bijv. Groene Tanden" value={company} onChange={(e) => setCompany(e.target.value)} />
          </label>
          {options?.choosable && edition && (
            <label className="field">
              <span>Editie (welke pagina's en agents je ziet)</span>
              <select aria-label="Editie" value={edition.id} onChange={(e) => void chooseEdition(e.target.value)}>
                {options.choices.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
            </label>
          )}
        </div>
      )}

      {step === 1 && (
        <div className="stack" role="radiogroup" aria-label="AI kiezen">
          {AI_CHOICES.map((c) => (
            <label key={c.id} className="row">
              <input type="radio" name="welkom-ai" checked={ai === c.id} onChange={() => setAi(c.id)} /> {c.label}
            </label>
          ))}
          {aiHelp && <p className="muted">{aiHelp}</p>}
          <p className="muted">Ook Google Gemini, Mistral, OpenRouter, Groq of een eigen AI-adres (bijv. LM Studio) kun je kiezen bij Instellingen → AI-aanbieder.</p>
        </div>
      )}

      {step === 2 &&
        (hasShop ? (
          <div className="stack">
            <label className="field">
              <span>Shopify-winkel (optioneel)</span>
              <input aria-label="Shopify-winkel" placeholder="mijnwinkel.myshopify.com" value={shop} onChange={(e) => setShop(e.target.value)} />
            </label>
            <p className="muted">Het echte koppelen (met toestemming in Shopify) doe je daarna bij Instellingen → Shopify. Geen webshop? Laat dit leeg.</p>
          </div>
        ) : (
          <p className="muted">Deze editie heeft geen webshop nodig. Ga verder.</p>
        ))}

      {step === 3 && (
        <div className="stack">
          <p>Probeer meteen iets: de Assistent maakt je eerste dagbriefing. Zonder gekoppelde gegevens zegt hij dat eerlijk.</p>
          {agentIds.includes("assistent") && (
            <div className="row">
              <button className="btn primary" disabled={busy} onClick={() => void makeBriefing()}>
                {busy ? "Bezig…" : "Maak mijn dagbriefing"}
              </button>
            </div>
          )}
          {briefing && <pre className="concept">{briefing.text}</pre>}
          {suggestions.length > 0 && (
            <>
              <p>Andere taken met één klik (bij Agents → Kant-en-klare taken):</p>
              <ul>
                {suggestions.map((t) => (
                  <li key={t.id}>
                    <strong>{t.title}</strong> — {t.description}
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
      )}

      {step === 4 && (
        <div className="stack">
          <ul className="stack">
            <li>
              <ShieldCheck size={14} aria-hidden className="inline-icon" /> <strong>Geld</strong>: een agent geeft nooit geld uit zonder jouw goedkeuring, en nooit boven de limiet die jij instelt.
            </li>
            <li>
              <strong>Niets naar buiten</strong> zonder jou: berichten, posts en advertenties blijven concepten tot jij ze goedkeurt of zelf plaatst.
            </li>
            <li>
              <strong>Logboek</strong>: alles wat een agent doet, staat met wie, wat, wanneer en waarom in het Logboek.
            </li>
            <li>
              <strong>Noodstop</strong>: de rode knop rechtsboven zet alle agents in één keer stil.
            </li>
          </ul>
          <label className="toggle">
            <input type="checkbox" checked={simple} onChange={(e) => setSimple(e.target.checked)} />
            <span>
              <strong>Eenvoudige weergave</strong>
              <span className="muted block">Alleen de belangrijkste pagina's in het menu. Later aan of uit te zetten bij Instellingen.</span>
            </span>
          </label>
        </div>
      )}

      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
      <div className="row">
        {step > 0 && (
          <button className="btn ghost" disabled={busy} onClick={() => setStep(step - 1)}>
            Vorige
          </button>
        )}
        {step < STEPS.length - 1 ? (
          <button className="btn primary" disabled={busy} onClick={() => setStep(step + 1)}>
            Volgende
          </button>
        ) : (
          <button className="btn primary" disabled={busy} onClick={() => void finish(false)}>
            Klaar
          </button>
        )}
      </div>
    </section>
  );
}

