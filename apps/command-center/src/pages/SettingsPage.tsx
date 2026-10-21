import { useEffect, useState } from "react";
import { KeyRound, PlugZap, Save, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { AiProvider, CheckResult, SecretName, SecretStatus, Settings } from "../lib/types";

const MODEL_HINTS: Record<AiProvider, string> = {
  ollama: "Leeg = het eerste model dat je in Ollama hebt gedownload",
  anthropic: "Leeg = claude-opus-5-5",
  openai: "Verplicht: vul de naam van het OpenAI-model in dat je wilt gebruiken",
};

const PROVIDERS: { id: AiProvider; label: string; note: string }[] = [
  { id: "ollama", label: "Ollama (lokaal)", note: "Gratis en offline. AI draait op deze computer." },
  { id: "openai", label: "OpenAI", note: "Met je eigen API-sleutel. Kosten per gebruik bij OpenAI." },
  { id: "anthropic", label: "Claude (Anthropic)", note: "Met je eigen API-sleutel. Kosten per gebruik bij Anthropic." },
];

type Feedback = { ok: boolean; text: string } | null;

function Message({ feedback }: { feedback: Feedback }) {
  if (!feedback) return null;
  return (
    <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
      {feedback.text}
    </p>
  );
}

/** Invoerveld voor één sleutel. De opgeslagen waarde wordt nooit getoond. */
function SecretField({ status, onChanged }: { status: SecretStatus; onChanged: () => void }) {
  const { backend } = useApp();
  const [value, setValue] = useState("");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const run = async (action: () => Promise<void>, done: string) => {
    setBusy(true);
    setFeedback(null);
    try {
      await action();
      setValue("");
      setFeedback({ ok: true, text: done });
      onChanged();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="secret-field">
      <div className="row between">
        <span className="field-label">
          <KeyRound size={14} aria-hidden /> {status.label}
        </span>
        <span className={`badge ${status.stored ? "ok" : "off"}`}>{status.stored ? "Opgeslagen" : "Niet ingesteld"}</span>
      </div>
      <div className="row">
        <input
          type="password"
          autoComplete="off"
          aria-label={status.label}
          placeholder={status.stored ? "Nieuwe sleutel om te vervangen" : "Plak hier je sleutel"}
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
        <button
          className="btn primary"
          disabled={busy || !value.trim()}
          onClick={() => run(() => backend.setSecret(status.name, value), "Veilig opgeslagen in de systeem-keyring")}
        >
          Opslaan
        </button>
        {status.stored && (
          <button
            className="btn ghost"
            disabled={busy}
            aria-label={`${status.label} verwijderen`}
            onClick={() => run(() => backend.deleteSecret(status.name), "Sleutel verwijderd")}
          >
            <Trash2 size={16} aria-hidden />
          </button>
        )}
      </div>
      <Message feedback={feedback} />
    </div>
  );
}

export function SettingsPage() {
  const { backend, settings, reloadSettings } = useApp();
  const [form, setForm] = useState<Settings | null>(settings);
  const [secrets, setSecrets] = useState<SecretStatus[]>([]);
  const [keyringError, setKeyringError] = useState<string | null>(null);
  const [saved, setSaved] = useState<Feedback>(null);
  const [ollama, setOllama] = useState<CheckResult | null>(null);
  const [supabase, setSupabase] = useState<CheckResult | null>(null);
  const [shop, setShop] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const [cleared, setCleared] = useState<Feedback>(null);

  const loadSecrets = () =>
    backend
      .secretStatus()
      .then((s) => {
        setSecrets(s);
        setKeyringError(null);
      })
      .catch((e) => {
        setSecrets([]);
        setKeyringError(errorText(e));
      });

  useEffect(() => setForm(settings), [settings]);
  useEffect(() => {
    loadSecrets();
  }, [backend]);

  if (!form) return <p className="muted">Laden…</p>;

  const update = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    setForm({ ...form, [key]: value });
    setSaved(null);
  };

  /** Slaat op en geeft true terug als dat lukte. */
  const save = async (next: Settings = form): Promise<boolean> => {
    try {
      const changes = await backend.saveSettings(next);
      await reloadSettings();
      setSaved({ ok: true, text: changes.length ? `Opgeslagen (${changes.length} wijziging(en))` : "Niets gewijzigd" });
      return true;
    } catch (e) {
      setSaved({ ok: false, text: errorText(e) });
      return false;
    }
  };

  /** Keuzes (aanbieder, demo-modus) worden meteen opgeslagen; tekstvelden via de knop. */
  const choose = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    const next = { ...form, [key]: value };
    setForm(next);
    void save(next);
  };

  const test = async (check: () => Promise<CheckResult>, set: (r: CheckResult) => void) => {
    setBusy(true);
    try {
      if (await save()) set(await check());
    } catch (e) {
      set({ ok: false, message: errorText(e), models: [] });
    } finally {
      setBusy(false);
    }
  };

  const testShop = async () => {
    setBusy(true);
    setShop(null);
    try {
      if (await save()) {
        const info = await backend.shopifyTest();
        setShop({ ok: true, text: `Verbonden met ${info.name} (${info.domain}, ${info.currency})` });
      }
    } catch (e) {
      setShop({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const clearDemo = async () => {
    try {
      await backend.clearDemo();
      setCleared({ ok: true, text: "Demogegevens gewist" });
    } catch (e) {
      setCleared({ ok: false, text: errorText(e) });
    } finally {
      setConfirmClear(false);
    }
  };

  const secret = (name: SecretName) => secrets.find((s) => s.name === name);
  const providerKey: SecretName | null =
    form.ai_provider === "openai" ? "openai_api_key" : form.ai_provider === "anthropic" ? "anthropic_api_key" : null;

  return (
    <div className="stack narrow">
      {keyringError && (
        <div className="card warning" role="alert">
          <strong>De systeem-keyring is niet bereikbaar</strong>
          <span className="muted">
            API-sleutels kunnen daardoor nu niet veilig worden opgeslagen. Log uit en weer in, of start de computer
            opnieuw. Technische melding: {keyringError}
          </span>
        </div>
      )}
      <section className="card">
        <h2>AI-aanbieder</h2>
        <p className="muted">Kies welke AI de agents gebruiken. Je kunt later altijd wisselen.</p>
        <div className="choices" role="radiogroup" aria-label="AI-aanbieder">
          {PROVIDERS.map((p) => (
            <label key={p.id} className={`choice${form.ai_provider === p.id ? " selected" : ""}`}>
              <input
                type="radio"
                name="provider"
                checked={form.ai_provider === p.id}
                onChange={() => choose("ai_provider", p.id)}
              />
              <span>
                <strong>{p.label}</strong>
                <span className="muted block">{p.note}</span>
              </span>
            </label>
          ))}
        </div>

        <label className="field">
          <span>Model</span>
          <input
            placeholder={MODEL_HINTS[form.ai_provider]}
            value={form.ai_model}
            onChange={(e) => update("ai_model", e.target.value.trim())}
          />
        </label>

        {form.ai_provider === "ollama" ? (
          <>
            <label className="field">
              <span>Ollama-adres</span>
              <input value={form.ollama_url} onChange={(e) => update("ollama_url", e.target.value)} />
            </label>
            <button className="btn ghost" disabled={busy} onClick={() => test(backend.checkOllama, setOllama)}>
              <PlugZap size={16} aria-hidden /> Verbinding testen
            </button>
            {ollama && (
              <Message
                feedback={{
                  ok: ollama.ok,
                  text: ollama.models.length ? `${ollama.message}: ${ollama.models.join(", ")}` : ollama.message,
                }}
              />
            )}
          </>
        ) : (
          providerKey && secret(providerKey) && <SecretField status={secret(providerKey)!} onChanged={loadSecrets} />
        )}
      </section>

      <section className="card">
        <h2>Database (Supabase)</h2>
        <p className="muted">
          Voor synchronisatie en back-up. Gebruik je eigen ARNET-project (niet in Frankfurt). Alleen de anon-sleutel —
          nooit de service_role-sleutel.
        </p>
        <label className="field">
          <span>Project-adres</span>
          <input
            placeholder="https://jouwproject.supabase.co"
            value={form.supabase_url}
            onChange={(e) => update("supabase_url", e.target.value.trim())}
          />
        </label>
        {secret("supabase_anon_key") && (
          <SecretField status={secret("supabase_anon_key")!} onChanged={loadSecrets} />
        )}
        <button className="btn ghost" disabled={busy} onClick={() => test(backend.testSupabase, setSupabase)}>
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        {supabase && <Message feedback={{ ok: supabase.ok, text: supabase.message }} />}
      </section>

      <section className="card">
        <h2>Webshop (Shopify)</h2>
        <p className="muted">
          De Shopify-agent leest alleen: producten, voorraad en bestellingen. Hij kan niets in je winkel veranderen. Maak
          in het Shopify Dev Dashboard een app met de rechten <code>read_products</code> en <code>read_orders</code>,
          installeer die op je winkel en vul hieronder de Client-ID en het Client-secret in.
        </p>
        <label className="field">
          <span>Winkelnaam</span>
          <input
            placeholder="jouwwinkel (van jouwwinkel.myshopify.com)"
            value={form.shopify_shop}
            onChange={(e) => update("shopify_shop", e.target.value.trim())}
          />
        </label>
        <label className="field">
          <span>Client-ID</span>
          <input
            autoComplete="off"
            value={form.shopify_client_id}
            onChange={(e) => update("shopify_client_id", e.target.value.trim())}
          />
        </label>
        {secret("shopify_client_secret") && (
          <SecretField status={secret("shopify_client_secret")!} onChanged={loadSecrets} />
        )}
        <details>
          <summary className="muted">Oudere winkel met een bestaand toegangstoken?</summary>
          {secret("shopify_access_token") && (
            <SecretField status={secret("shopify_access_token")!} onChanged={loadSecrets} />
          )}
        </details>
        <button className="btn ghost" disabled={busy} onClick={testShop}>
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        <Message feedback={shop} />
      </section>

      <section className="card">
        <h2>Algemeen</h2>
        <label className="toggle">
          <input type="checkbox" checked={form.demo_mode} onChange={(e) => choose("demo_mode", e.target.checked)} />
          <span>
            <strong>Demo-modus</strong>
            <span className="muted block">
              Agents maken voorbeeldtaken en vragen om goedkeuring, zonder iets echt uit te voeren. Het dashboard toont
              voorbeeldcijfers zolang er geen webshop gekoppeld is.
            </span>
          </span>
        </label>
        <div className="row">
          {confirmClear ? (
            <>
              <span>Alle demotaken en -goedkeuringen wissen?</span>
              <button className="btn stop" onClick={clearDemo}>
                Ja, wissen
              </button>
              <button className="btn ghost" onClick={() => setConfirmClear(false)}>
                Annuleren
              </button>
            </>
          ) : (
            <button className="btn ghost" onClick={() => setConfirmClear(true)}>
              Demogegevens wissen
            </button>
          )}
          <Message feedback={cleared} />
        </div>
      </section>

      <div className="row">
        <button className="btn primary" onClick={() => save()}>
          <Save size={16} aria-hidden /> Instellingen opslaan
        </button>
        <Message feedback={saved} />
      </div>
    </div>
  );
}
