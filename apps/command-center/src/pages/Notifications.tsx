import { useCallback } from "react";
import { useApp } from "../App";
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
};

const STATUS: Record<NotificationStatus, { label: string; tone: string }> = {
  wacht: { label: "Wacht", tone: "planned" },
  verstuurd: { label: "Verstuurd", tone: "ok" },
  mislukt: { label: "Mislukt", tone: "danger" },
  vervallen: { label: "Niet meer nodig", tone: "off" },
};

export function Notifications() {
  const { backend, settings, navigate } = useApp();
  const list = usePolled(useCallback(() => backend.listNotifications(100), [backend]), 10000);
  const channels = [settings?.whatsapp_phone && "WhatsApp", settings?.notify_desktop && "bureaublad"].filter(Boolean);

  return (
    <div className="stack">
      <p className="lead">
        Wat de Executive Assistant je heeft laten weten.{" "}
        {channels.length ? (
          <>Kanalen: {channels.join(" en ")}.</>
        ) : (
          <>Er is nog geen kanaal ingesteld.</>
        )}{" "}
        <button className="link" onClick={() => navigate("settings", "meldingen")}>
          Meldingen instellen
        </button>
      </p>
      {list.data?.length ? (
        <table className="log-table">
          <thead>
            <tr>
              <th>Tijd</th>
              <th>Soort</th>
              <th>Melding</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {list.data.map((n) => (
              <tr key={n.id}>
                <td className="nowrap">{formatDateTime(n.sent_at ?? n.created_at)}</td>
                <td className="muted">{KIND[n.kind] ?? n.kind}</td>
                <td className="pre-line">
                  {n.text}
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
      ) : (
        <div className="card empty">
          <p>Nog geen meldingen.</p>
        </div>
      )}
    </div>
  );
}
