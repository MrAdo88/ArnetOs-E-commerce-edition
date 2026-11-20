import { useCallback, useState } from "react";
import { ArrowDown, ArrowRight, ArrowUp, ChevronRight, Eye, EyeOff, RotateCcw, SlidersHorizontal } from "lucide-react";
import { useApp } from "../App";
import { EditionSection, SystemSection, useAiStatus } from "./Dashboard";
import { Fold } from "../components/Fold";
import type { Page } from "../lib/navigatie";
import { HOME_BLOCKS, homeSuggestions, type HomeSuggestion } from "../lib/rules";
import { usePolled } from "../lib/hooks";
import type { HomeBlock } from "../lib/types";

// Onder het Command Workspace-dashboard (B92): de bestaande extra blokken per editie (B73) blijven
// bestaan en aan te passen: aanbevolen voor vandaag, bedrijf en editie, systeem en briefing, browser.

/** Blokken onder de vaste indeling van het ontwerp (de vier oude panelen zitten nu in het ontwerp zelf). */
export const MORE_BLOCKS: HomeBlock[] = ["aanbevolen", "bedrijf", "systeem", "browser"];

const BLOCK_LABEL: Record<HomeBlock, string> = {
  vandaag: "Vandaag",
  agents: "AI Agent Status",
  activiteit: "Recente activiteit",
  snelstart: "Snel starten",
  aanbevolen: "Aanbevolen voor vandaag",
  bedrijf: "Bedrijf en editie",
  systeem: "Systeemstatus en briefing",
  browser: "Browser",
};

function useSuggestions(): HomeSuggestion[] {
  const { backend, settings, allPages } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 15000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 100), [backend]), 10000);
  const shop = usePolled(useCallback(() => backend.shopifySummary(), [backend]), 60000);
  const hasInvoices = allPages.includes("invoices");
  const invoices = usePolled(useCallback(() => (hasInvoices ? backend.invoicesList() : Promise.resolve([])), [backend, hasInvoices]), 60000);
  const ai = useAiStatus();
  const today = new Date().toISOString().slice(0, 10);
  const realShop = settings?.shopify_shop && shop.data?.last_sync ? shop.data : null;
  return homeSuggestions({
    pendingApprovals: approvals.data?.length ?? 0,
    agentSignals: (agents.data ?? []).filter((a) => a.signal).map((a) => ({ name: a.name, signal: a.signal! })),
    aiReady: ai.aiReady,
    lowStock: realShop?.low_stock ?? [],
    lateInvoices: (invoices.data ?? []).filter((i) => i.status === "verstuurd" && i.due_date && i.due_date < today).length,
    shopLinked: !!settings?.shopify_shop,
    hasShopPage: allPages.includes("webshop"),
    hasInvoices,
  });
}

function Suggestions() {
  const { navigate } = useApp();
  const list = useSuggestions();
  if (list.length === 0) return null;
  return (
    <section>
      <h2 className="home-h2">Aanbevolen voor vandaag</h2>
      <div className="suggest-row">
        {list.map((s) => (
          <button key={s.id} className="card suggest" onClick={() => navigate(s.page as Page)}>
            <span className={`suggest-icon ${s.tone}`} aria-hidden>
              <ArrowRight size={18} />
            </span>
            <span className="grow">
              {s.title}
              <small>{s.text}</small>
            </span>
            <ChevronRight size={18} className="muted" aria-hidden />
          </button>
        ))}
      </div>
    </section>
  );
}

/** Home aanpassen: blokken verbergen en verplaatsen; standaard herstellen. Niets verandert vanzelf. */
function Customize({ onDone }: { onDone: () => void }) {
  const { weergave, setWeergave } = useApp();
  const order = (weergave.block_order.length ? weergave.block_order : HOME_BLOCKS).filter((b) => MORE_BLOCKS.includes(b));
  const move = (b: HomeBlock, d: -1 | 1) => {
    const i = order.indexOf(b);
    const j = i + d;
    if (j < 0 || j >= order.length) return;
    const next = [...order];
    [next[i], next[j]] = [next[j], next[i]];
    setWeergave({ block_order: [...HOME_BLOCKS.filter((x) => !MORE_BLOCKS.includes(x)), ...next] });
  };
  const toggle = (b: HomeBlock) => setWeergave({ hidden_blocks: weergave.hidden_blocks.includes(b) ? weergave.hidden_blocks.filter((x) => x !== b) : [...weergave.hidden_blocks, b] });
  return (
    <section className="card customize" aria-label="Home aanpassen">
      <h2>Home aanpassen</h2>
      <p className="muted">Kies welke extra blokken je onder je dashboard ziet en in welke volgorde.</p>
      <ul className="customize-list">
        {order.map((b, i) => {
          const hidden = weergave.hidden_blocks.includes(b);
          return (
            <li key={b} className={hidden ? "muted" : ""}>
              <span className="grow">{BLOCK_LABEL[b]}</span>
              <button className="icon-btn" disabled={i === 0} onClick={() => move(b, -1)} aria-label={`${BLOCK_LABEL[b]} omhoog`}>
                <ArrowUp size={16} aria-hidden />
              </button>
              <button className="icon-btn" disabled={i === order.length - 1} onClick={() => move(b, 1)} aria-label={`${BLOCK_LABEL[b]} omlaag`}>
                <ArrowDown size={16} aria-hidden />
              </button>
              <button className="icon-btn" onClick={() => toggle(b)} aria-label={hidden ? `${BLOCK_LABEL[b]} tonen` : `${BLOCK_LABEL[b]} verbergen`}>
                {hidden ? <EyeOff size={16} aria-hidden /> : <Eye size={16} aria-hidden />}
              </button>
            </li>
          );
        })}
      </ul>
      <div className="row">
        <button className="btn primary" onClick={onDone}>
          Klaar
        </button>
        <button className="btn ghost" onClick={() => setWeergave({ block_order: [...HOME_BLOCKS], hidden_blocks: [] })}>
          <RotateCcw size={15} aria-hidden /> Standaard herstellen
        </button>
      </div>
    </section>
  );
}

/** De extra blokken onder het dashboard, in de volgorde die de gebruiker kiest. */
export function HomeMore() {
  const { weergave } = useApp();
  const [editing, setEditing] = useState(false);
  const order = (weergave.block_order.length ? weergave.block_order : HOME_BLOCKS).filter((b) => MORE_BLOCKS.includes(b) && !weergave.hidden_blocks.includes(b));
  return (
    <div className="cw-more-blocks stack">
      {order.map((b) => {
        switch (b) {
          case "aanbevolen":
            return <Suggestions key={b} />;
          case "bedrijf":
            return (
              <Fold key={b} title="Bedrijf en apps voor jouw editie" hint="Cijfers van vandaag en aanbevolen gratis programma's">
                <EditionSection />
              </Fold>
            );
          case "systeem":
            return (
              <Fold key={b} title="Status van ARNET" hint="AI-aanbieder, database, agentdienst en de briefing">
                <SystemSection />
              </Fold>
            );
          case "browser":
            return null; // staat sinds 19-11 vast onder het neurale web (Home.tsx)
          default:
            return null;
        }
      })}
      {editing ? (
        <Customize onDone={() => setEditing(false)} />
      ) : (
        <button className="btn ghost small customize-btn" onClick={() => setEditing(true)}>
          <SlidersHorizontal size={15} aria-hidden /> Home aanpassen
        </button>
      )}
    </div>
  );
}
