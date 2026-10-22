import { useCallback, useEffect, useState } from "react";
import { Clapperboard, Cpu, Database, OctagonX, Radio, Server, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { demoKpis } from "../lib/demo";
import { budgetPercent, formatDateTime, formatEuro, formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { CheckResult, RuntimeInfo, SecretStatus, ShopSummary } from "../lib/types";
import { PLATFORMS } from "./Stream";

const PROVIDER_NAMES = { ollama: "Ollama (lokaal)", openai: "OpenAI", anthropic: "Claude (Anthropic)" };
const DAYS = ["ma", "di", "wo", "do", "vr", "za", "zo"];
const WEEKDAY = ["zo", "ma", "di", "wo", "do", "vr", "za"];

/** Labels voor de laatste 7 dagen, eindigend met vandaag. */
function lastSevenDays(): string[] {
  return Array.from({ length: 7 }, (_, i) => {
    const d = new Date();
    d.setDate(d.getDate() - (6 - i));
    return WEEKDAY[d.getDay()];
  });
}

function Bars({ values, labels, format }: { values: number[]; labels: string[]; format: (v: number) => string }) {
  const max = Math.max(...values, 1);
  return (
    <div className="bars" aria-label="Omzet afgelopen 7 dagen">
      {values.map((v, i) => (
        <div key={i} className="bar-col">
          <div className="bar" style={{ height: `${Math.round((v / max) * 100)}%` }} title={format(v)} />
          <span>{labels[i]}</span>
        </div>
      ))}
    </div>
  );
}

function ShopToday({ s }: { s: ShopSummary }) {
  const money = (c: number) => formatMoney(c, s.currency);
  return (
    <div className="grid two">
      <div className="card">
        <div className="card-label">Omzet vandaag · {s.shop_name}</div>
        <div className="kpi">{money(s.revenue_today_cents)}</div>
        <Bars values={s.revenue_last_7_days} labels={lastSevenDays()} format={money} />
        <div className="card-note">Bijgewerkt {s.last_sync ? formatDateTime(s.last_sync) : "–"}</div>
      </div>
      <div className="card">
        <div className="card-label">Bestellingen vandaag</div>
        <div className="kpi">{s.orders_today}</div>
        <div className="card-label spaced">Bijna uitverkocht</div>
        <div className="kpi small">{s.low_stock.length}</div>
        <div className="card-note">{s.low_stock.length ? s.low_stock.join(", ") : "Alle voorraad is in orde"}</div>
      </div>
    </div>
  );
}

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

function runtimeCard(info: RuntimeInfo | null): { value: string; note: string; tone: Tone } {
  if (!info) return { value: "Controleren…", note: "", tone: "off" };
  const s = info.status;
  if (!info.alive || !s) {
    return {
      value: "Draait niet",
      note: s ? `Laatst actief ${formatDateTime(s.last_tick)}` : "Nog nooit gestart",
      tone: "warn",
    };
  }
  if (s.paused) return { value: "Gepauzeerd", note: "Door de noodstop", tone: "danger" };
  if (s.last_error) return { value: "Draait, met fout", note: s.last_error, tone: "warn" };
  return { value: "Actief", note: s.demo_mode ? "Demo-modus: er wordt niets echt uitgevoerd" : "Agents werken", tone: "ok" };
}

/** Creators Edition: de volgende livestream en de eigen video's (echte gegevens, geen voorbeeldcijfers). */
function ContentToday() {
  const { backend, navigate } = useApp();
  const stream = usePolled(useCallback(() => backend.streamOverview(), [backend]), 30000);
  const videos = usePolled(useCallback(() => backend.videoList(), [backend]), 30000);
  const next = stream.data?.upcoming[0];
  const done = next ? next.checklist.filter((c) => c.done).length : 0;
  const latest = videos.data?.[0];

  return (
    <section>
      <h2 className="section-title">Jouw content</h2>
      <div className="grid two">
        <button className="card card-button" onClick={() => navigate("stream")}>
          <div className="card-label">
            <Radio size={14} aria-hidden /> Volgende livestream
          </div>
          {next ? (
            <>
              <div className="kpi small">{next.title}</div>
              <div className="card-note">
                {formatDateTime(next.starts_at)} · {PLATFORMS.find((p) => p.id === next.platform)?.label} · checklist {done}/
                {next.checklist.length}
              </div>
            </>
          ) : (
            <div className="card-note">Nog niets gepland. Plan je volgende stream →</div>
          )}
        </button>
        <button className="card card-button" onClick={() => navigate("video")}>
          <div className="card-label">
            <Clapperboard size={14} aria-hidden /> Video's
          </div>
          <div className="kpi">{videos.data ? videos.data.length : "–"}</div>
          <div className="card-note">{latest ? `Nieuwste: ${latest.name}` : "Nog geen video's gemaakt. Naar Video →"}</div>
        </button>
      </div>
    </section>
  );
}

export function Dashboard() {
  const { backend, settings, stop, navigate, pendingApprovals, edition } = useApp();
  const [ollama, setOllama] = useState<CheckResult | null>(null);
  const [secrets, setSecrets] = useState<SecretStatus[] | null>(null);
  const [keyringError, setKeyringError] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const runtime = usePolled(useCallback(() => backend.runtimeStatus(), [backend]));
  const briefing = usePolled(useCallback(() => backend.latestBriefing(), [backend]), 30000);
  const shop = usePolled(useCallback(() => backend.shopifySummary(), [backend]), 30000);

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
  const rt = runtimeCard(runtime.data);
  const realShop = settings.shopify_shop && shop.data?.last_sync ? shop.data : null;

  const k = demoKpis;
  const adPct = budgetPercent(k.adSpendToday, k.adBudgetToday);

  return (
    <div className="stack">
      {error && <div className="error-banner">{error}</div>}

      <section>
        <h2 className="section-title">Systeemstatus</h2>
        <div className="grid four">
          <StatusCard icon={Cpu} title="AI-aanbieder" value={PROVIDER_NAMES[provider]} note={aiNote} tone={aiReady ? "ok" : "warn"} />
          <StatusCard
            icon={Database}
            title="Database (Supabase)"
            value={supabaseReady ? "Ingesteld" : "Niet gekoppeld"}
            note={supabaseReady ? "Test de verbinding bij Instellingen" : "Koppel je project bij Instellingen"}
            tone={supabaseReady ? "ok" : "off"}
          />
          <StatusCard icon={Server} title="Agent-runtime" value={rt.value} note={rt.note} tone={rt.tone} />
          <StatusCard
            icon={OctagonX}
            title="Noodstop"
            value={stop?.active ? "Actief" : "Uit"}
            note={stop?.active ? "Alle agents gepauzeerd" : "Agents mogen werken"}
            tone={stop?.active ? "danger" : "ok"}
          />
        </div>
      </section>

      <section className="grid two">
        <div className="card briefing">
          <div className="card-label">
            <Sparkles size={14} aria-hidden /> Briefing van de CEO-agent
          </div>
          {briefing.data ? (
            <>
              <p className="briefing-text">{briefing.data.text}</p>
              <div className="card-note">
                {formatDateTime(briefing.data.created_at)} ·{" "}
                {briefing.data.source === "sjabloon" ? "vaste tekst (geen AI beschikbaar)" : `geschreven met ${briefing.data.source.replace("ai:", "")}`}
              </div>
            </>
          ) : (
            <p className="muted">Nog geen briefing. De CEO-agent maakt er elke dag één zodra de agent-runtime draait.</p>
          )}
        </div>
        <button className="card card-button" onClick={() => navigate("approvals")}>
          <div className="card-label">Wacht op jouw goedkeuring</div>
          <div className="kpi">{pendingApprovals ?? "–"}</div>
          <div className="card-note">Bekijk goedkeuringen →</div>
        </button>
      </section>

      {edition?.id === "creators" ? (
        <ContentToday />
      ) : (
        <section>
          <h2 className="section-title">
            Bedrijf vandaag{" "}
            {realShop ? (
              <span className="badge ok">Echte winkelcijfers</span>
            ) : (
              settings.demo_mode && <span className="badge demo">Voorbeeldcijfers</span>
            )}
          </h2>
          {realShop ? (
            <ShopToday s={realShop} />
          ) : settings.demo_mode ? (
            <div className="grid two">
              <div className="card">
                <div className="card-label">Omzet vandaag</div>
                <div className="kpi">{formatEuro(k.revenueToday)}</div>
                <Bars values={k.revenueLast7Days} labels={DAYS} format={formatEuro} />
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
            </div>
          ) : (
            <div className="card empty">
              {settings.shopify_shop
                ? "Je winkel is gekoppeld, maar de gegevens zijn nog niet gelezen. Kijk bij Webshop."
                : "Er is nog geen webshop gekoppeld. Koppel je Shopify-winkel bij Instellingen, of zet de demo-modus aan om voorbeeldcijfers te zien."}
            </div>
          )}
        </section>
      )}
    </div>
  );
}
