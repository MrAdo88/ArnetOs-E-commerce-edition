import { useCallback, useState } from "react";
import { useApp } from "../App";
import { CollapsibleText } from "../components/MoreInfo";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { NotificationStatus } from "../lib/types";

const KIND: Record<string, string> = {
  goedkeuring: "Goedkeuring",
  budget: "Budget",
  omzet: "Omzet",
  voorraad: "Voorraad",
  briefing: "Briefing",
  btw: "Btw",
  klantvraag: "Klantvraag",
  actie: "Actie",
  advertentie: "Advertentie",
  dropshipping: "Dropshipping",
  livestream: "Livestream",
  prestatie: "Prestatie",
  werk: "Opdracht",
  koppeling: "Koppeling",
  regel: "Regel",
  offerte: "Offerte",
  inkoop: "Inkoop",
};

const STATUS: Record<NotificationStatus, { label: string; tone: string }> = {
  wacht: { label: "Wacht", tone: "planned" },
  verstuurd: { label: "Verstuurd", tone: "ok" },
  mislukt: { label: "Mislukt", tone: "danger" },
  vervallen: { label: "Niet meer nodig", tone: "off" },
};

function quietHoursText(from: number, until: number): string {
  if (from === until) return "uit";
  const fmt = (h: number) => `${String(h).padStart(2, "0")}:00`;
  return `${fmt(from)}–${fmt(until)}`;
}

export function Notifications() {
  const { backend, settings, navigate } = useApp();
  const list = usePolled(useCallback(() => backend.listNotifications(100), [backend]), 10000);
  const briefing = usePolled(useCallback(() => backend.latestBriefing(), [backend]), 30000);
  const [busy, setBusy] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ ok: boolean; text: string } | null>(null);
  const [filter, setFilter] = useState<"alle" | "mislukt" | "wacht">("alle");

  const channels = [settings?.whatsapp_phone && "WhatsApp", settings?.notify_desktop && "bureaublad"].filter(Boolean);
  const pendingCount = (list.data ?? []).filter((n) => n.status === "wacht").length;
  const quietLabel = settings ? quietHoursText(settings.quiet_from, settings.quiet_until) : "22:00–08:00";

  async function runAction(key: string, fn: () => Promise<{ ok: boolean; text: string }>) {
    setBusy(key);
    setNotice(null);
    try {
      const res = await fn();
      setNotice(res);
      await Promise.all([list.reload(), briefing.reload()]);
    } catch (e) {
      const text = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
      setNotice({ ok: false, text });
    } finally {
      setBusy(null);
    }
  }

  function handleCheckSignals() {
    void runAction("check", async () => {
      const r = await backend.notificationsCheckNow();
      if (r.emergency_stop) {
        return { ok: false, text: "Noodstop is actief: er worden geen meldingen verstuurd zolang de noodstop aan staat." };
      }
      const parts = [
        `${r.collected} nieuwe signalen gevonden`,
        `${r.sent} verstuurd`,
        `${r.pending} wachtend`,
      ];
      if (r.waiting) parts.push(`wacht vanwege: ${r.waiting}`);
      return { ok: true, text: `${parts.join(" · ")}.` };
    });
  }

  function handleRefreshBriefing() {
    void runAction("refresh", async () => {
      const b = await backend.briefingRefreshNow();
      return { ok: true, text: `Briefing vernieuwd (${b.source === "sjabloon" ? "vaste tekst" : b.source}).` };
    });
  }

  function handleSendBriefing() {
    void runAction("send", async () => {
      const r = await backend.briefingSendNow();
      const summary = r.channels.map((c) => `${c.channel}: ${c.ok ? c.message : `mislukt (${c.message})`}`).join(" · ");
      const anyOk = r.channels.some((c) => c.ok);
      return { ok: anyOk, text: anyOk ? `Briefing verstuurd — ${summary}.` : `Briefing versturen mislukt — ${summary}.` };
    });
  }

  function handleSendTest() {
    void runAction("test", async () => {
      const r = await backend.sendTestNotification();
      const summary = r.map((c) => `${c.channel}: ${c.ok ? c.message : `mislukt (${c.message})`}`).join(" · ");
      return { ok: r.some((c) => c.ok), text: `Testmelding — ${summary}.` };
    });
  }

  return (
    <div className="stack">
      <p className="lead">
        Wat de Executive Assistant je heeft laten weten over goedkeuringen, budgetwijzigingen, omzet, prestaties en briefings.{" "}
        {channels.length ? (
          <>Kanalen: {channels.join(" en ")}.</>
        ) : (
          <>Er is nog geen kanaal ingesteld.</>
        )}{" "}
        Stille uren: {quietLabel}. {pendingCount > 0 ? <>Wachtend in rij: {pendingCount}. </> : null}
        <button className="link" onClick={() => navigate("settings", "meldingen")}>
          Meldingen instellen
        </button>
      </p>

      <div className="card stack">
        <div className="row between wrap">
          <div>
            <h3>Proactieve briefing &amp; signalen</h3>
            <p className="muted">
              {briefing.data
                ? `Laatste briefing (${briefing.data.day}, ${briefing.data.source === "sjabloon" ? "vaste tekst" : briefing.data.source}) · ${formatDateTime(briefing.data.created_at)}`
                : "Nog geen briefing gemaakt vandaag. Vernieuw om de actuele stand op te halen."}
            </p>
          </div>
          <div className="row wrap">
            <button type="button" className="btn" disabled={busy !== null} onClick={handleCheckSignals}>
              {busy === "check" ? "Controleren..." : "Signalen nu controleren"}
            </button>
            <button type="button" className="btn" disabled={busy !== null} onClick={handleRefreshBriefing}>
              {busy === "refresh" ? "Vernieuwen..." : "Briefing vernieuwen"}
            </button>
            <button type="button" className="btn primary" disabled={busy !== null} onClick={handleSendBriefing}>
              {busy === "send" ? "Versturen..." : "Briefing nu sturen"}
            </button>
            <button type="button" className="btn" disabled={busy !== null} onClick={handleSendTest}>
              {busy === "test" ? "Testen..." : "Testmelding"}
            </button>
          </div>
        </div>
        {notice && (
          <p className={notice.ok ? "ok-text" : "error-text"} role="status">
            {notice.text}
          </p>
        )}
        {briefing.data ? (
          <CollapsibleText text={briefing.data.text} maxChars={500} />
        ) : null}
      </div>

      {list.data?.length ? (() => {
        const all = list.data;
        const failed = all.filter((n) => n.status === "mislukt");
        const pending = all.filter((n) => n.status === "wacht");
        const activeFilter =
          (filter === "mislukt" && failed.length > 0) || (filter === "wacht" && pending.length > 0) ? filter : "alle";
        const visible = activeFilter === "mislukt" ? failed : activeFilter === "wacht" ? pending : all;
        const summary = [
          failed.length > 0 ? `${failed.length} mislukt` : "",
          pending.length > 0 ? `${pending.length} wachtend` : "",
        ]
          .filter(Boolean)
          .join(" · ");
        return (
          <>
            {(failed.length > 0 || pending.length > 0) && (
              <div
                className={failed.length > 0 ? "card warning stack" : "card stack"}
                role="note"
                aria-label="Status meldingen"
              >
                <div className="row between wrap">
                  <div>
                    <strong>{summary}</strong>
                    <p className="muted">
                      {failed.length > 0
                        ? "Controleer je meldingskanalen (WhatsApp of bureaublad) bij Instellingen → Meldingen als bezorging blijft mislukken."
                        : "Wachtende meldingen worden bezorgd zodra een kanaal bereikbaar is buiten de stille uren."}
                    </p>
                  </div>
                  <div className="row wrap">
                    {failed.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "mislukt" ? "alle" : "mislukt")}
                      >
                        {activeFilter === "mislukt" ? "Alle meldingen tonen" : `Alleen mislukt tonen (${failed.length})`}
                      </button>
                    )}
                    {pending.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "wacht" ? "alle" : "wacht")}
                      >
                        {activeFilter === "wacht" ? "Alle meldingen tonen" : `Alleen wachtend tonen (${pending.length})`}
                      </button>
                    )}
                  </div>
                </div>
              </div>
            )}
            <table className="log-table" aria-label="Lijst meldingen">
              <thead>
                <tr>
                  <th>Tijd</th>
                  <th>Soort</th>
                  <th>Melding</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {visible.map((n) => (
                  <tr key={n.id}>
                    <td className="nowrap">{formatDateTime(n.sent_at ?? n.created_at)}</td>
                    <td className="muted">{KIND[n.kind] ?? n.kind}</td>
                    <td>
                      <CollapsibleText text={n.text} maxChars={500} />
                      {n.error && <span className="error-text block">{n.error}</span>}
                    </td>
                    <td className="nowrap">
                      <span className={`badge ${STATUS[n.status].tone}`}>{STATUS[n.status].label}</span>
                      {n.channels && <span className="muted block">via {n.channels}</span>}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        );
      })() : (
        <div className="card empty">
          <p>Nog geen meldingen.</p>
        </div>
      )}
    </div>
  );
}
