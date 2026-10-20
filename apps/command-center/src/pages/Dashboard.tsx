import { useEffect, useState } from "react";
import { Cpu, Database, OctagonX, Server } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { demoApprovals, demoKpis } from "../lib/demo";
import { budgetPercent, formatEuro } from "../lib/format";
import type { CheckResult, SecretStatus } from "../lib/types";

const PROVIDER_NAMES = { ollama: "Ollama (lokaal)", openai: "OpenAI", anthropic: "Claude (Anthropic)" };
const DAYS = ["ma", "di", "wo", "do", "vr", "za", "zo"];

type Tone = "ok" | "warn" | "off" | "danger";

function StatusCard(props: { icon: typeof Cpu; title: string; value: string; note: string; tone: Tone }) {
  const Icon = props.icon;
  return (
    <div className="card status-card">
      <div className={`status-dot ${props.tone}`} aria-hidden />
      <Icon size={20} className="status-icon" aria-hidden />
      <div>
        <div className="card-label">{props.title}</div>
        <div className="status-value">{props.value}</div>
        <div className="card-note">{props.note}</div>
      </div>
    </div>
  );
}

export function Dashboard() {
  const { backend, settings, stop, navigate } = useApp();
  const [ollama, setOllama] = useState<CheckResult | null>(null);
  const [secrets, setSecrets] = useState<SecretStatus[] | null>(null);
  const [keyringError, setKeyringError] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    backend.checkOllama().then(setOllama).catch((e) => setError(errorText(e)));
    backend.secretStatus().then(setSecrets).catch(() => setKeyringError(true));
  }, [backend]);

  if (!settings) return <p className="muted">Laden…</p>;

  const provider = settings.ai_provider;
  const keyStored = (name: string) => secrets?.find((s) => s.name === name)?.stored ?? false;
  const aiReady =
    provider === "ollama" ? ollama?.ok ?? false : keyStored(provider === "openai" ? "openai_api_key" : "anthropic_api_key");
  const aiNote =
    provider === "ollama"
      ? ollama?.message ?? "Controleren…"
      : keyringError
        ? "Systeem-keyring niet bereikbaar"
        : aiReady
          ? "API-sleutel staat in de keyring"
          : "Nog geen API-sleutel ingesteld";
  const supabaseReady = settings.supabase_url !== "" && keyStored("supabase_anon_key");

  const k = demoKpis;
  const maxDay = Math.max(...k.revenueLast7Days);
  const adPct = budgetPercent(k.adSpendToday, k.adBudgetToday);

  return (
    <div className="stack">
      {error && <div className="error-banner">{error}</div>}

      <section>
        <h2 className="section-title">Systeemstatus</h2>
        <div className="grid four">
          <StatusCard
            icon={Cpu}
            title="AI-aanbieder"
            value={PROVIDER_NAMES[provider]}
            note={aiNote}
            tone={aiReady ? "ok" : "warn"}
          />
          <StatusCard
            icon={Database}
            title="Database (Supabase)"
            value={supabaseReady ? "Ingesteld" : "Niet gekoppeld"}
            note={supabaseReady ? "Test de verbinding bij Instellingen" : "Koppel je project bij Instellingen"}
            tone={supabaseReady ? "ok" : "off"}
          />
          <StatusCard
            icon={Server}
            title="Agent-runtime"
            value="Nog niet geïnstalleerd"
            note="Komt in Fase 3"
            tone="off"
          />
          <StatusCard
            icon={OctagonX}
            title="Noodstop"
            value={stop?.active ? "Actief" : "Uit"}
            note={stop?.active ? "Alle agents gepauzeerd" : "Agents mogen werken"}
            tone={stop?.active ? "danger" : "ok"}
          />
        </div>
      </section>

      <section>
        <h2 className="section-title">
          Bedrijf vandaag {settings.demo_mode && <span className="badge demo">Voorbeeldcijfers</span>}
        </h2>
        {settings.demo_mode ? (
          <div className="grid three">
            <div className="card">
              <div className="card-label">Omzet vandaag</div>
              <div className="kpi">{formatEuro(k.revenueToday)}</div>
              <div className="bars" aria-label="Omzet afgelopen 7 dagen">
                {k.revenueLast7Days.map((v, i) => (
                  <div key={i} className="bar-col">
                    <div className="bar" style={{ height: `${Math.round((v / maxDay) * 100)}%` }} title={formatEuro(v)} />
                    <span>{DAYS[i]}</span>
                  </div>
                ))}
              </div>
            </div>
            <div className="card">
              <div className="card-label">Bestellingen vandaag</div>
              <div className="kpi">{k.ordersToday}</div>
              <div className="card-label spaced">Advertentie-uitgaven</div>
              <div className="kpi small">
                {formatEuro(k.adSpendToday)} <span className="muted">van {formatEuro(k.adBudgetToday)}</span>
              </div>
              <div className="progress" role="progressbar" aria-valuenow={adPct} aria-valuemin={0} aria-valuemax={100}>
                <div className={`progress-fill${adPct >= 80 ? " warn" : ""}`} style={{ width: `${adPct}%` }} />
              </div>
              <div className="card-note">{adPct}% van het dagbudget gebruikt</div>
            </div>
            <button className="card card-button" onClick={() => navigate("approvals")}>
              <div className="card-label">Wacht op jouw goedkeuring</div>
              <div className="kpi">{demoApprovals.length}</div>
              <div className="card-note">Bekijk goedkeuringen →</div>
            </button>
          </div>
        ) : (
          <div className="card empty">
            Er is nog geen webshop gekoppeld. De Shopify-koppeling komt in Fase 4. Zet de demo-modus aan bij
            Instellingen om voorbeeldcijfers te zien.
          </div>
        )}
      </section>
    </div>
  );
}
