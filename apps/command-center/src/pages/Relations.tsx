import { useCallback, useState } from "react";
import { Archive, ArchiveRestore, Award, Download, Pencil, Plus, Search, Users, X } from "lucide-react";
import { useApp } from "../App";
import { CustomerRadarTab } from "../components/CustomerRadarTab";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import type { Relation, RelationInput, RelationKind } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const KIND_LABEL: Record<RelationKind, string> = { klant: "Klant", leverancier: "Leverancier", beide: "Klant en leverancier" };

const empty = (): RelationInput => ({
  kind: "klant",
  name: "",
  contact: "",
  email: "",
  phone: "",
  address: "",
  kvk: "",
  vat_id: "",
  iban: "",
  payment_days: 14,
  notes: "",
});

function RelationForm({ initial, onSave, onCancel }: { initial: RelationInput; onSave: (r: RelationInput) => Promise<void>; onCancel: () => void }) {
  const [r, setR] = useState<RelationInput>(initial);
  const [error, setError] = useState<string | null>(null);
  const set = (k: keyof RelationInput) => (e: { target: { value: string } }) =>
    setR({ ...r, [k]: k === "payment_days" ? Number.parseInt(e.target.value || "0", 10) : e.target.value });
  const save = async () => {
    try {
      await onSave(r);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <div className="form-grid">
        <label className="field">
          <span>Soort</span>
          <select value={r.kind} onChange={set("kind")}>
            <option value="klant">Klant</option>
            <option value="leverancier">Leverancier</option>
            <option value="beide">Klant en leverancier</option>
          </select>
        </label>
        <label className="field wide">
          <span>Naam (bedrijf of persoon)</span>
          <input value={r.name} onChange={set("name")} />
        </label>
        <label className="field">
          <span>Contactpersoon</span>
          <input value={r.contact} onChange={set("contact")} />
        </label>
        <label className="field">
          <span>E-mail</span>
          <input inputMode="email" value={r.email} onChange={set("email")} />
        </label>
        <label className="field">
          <span>Telefoon</span>
          <input inputMode="tel" value={r.phone} onChange={set("phone")} />
        </label>
        <label className="field wide">
          <span>Adres</span>
          <textarea rows={2} value={r.address} onChange={set("address")} placeholder={"Straat 1\n1234 AB Plaats"} />
        </label>
        <label className="field">
          <span>KvK-nummer</span>
          <input value={r.kvk} onChange={set("kvk")} placeholder="8 cijfers" />
        </label>
        <label className="field">
          <span>Btw-nummer</span>
          <input value={r.vat_id} onChange={set("vat_id")} placeholder="NL123456789B01" />
        </label>
        <label className="field">
          <span>IBAN</span>
          <input value={r.iban} onChange={set("iban")} />
        </label>
        <label className="field">
          <span>Betaaltermijn (dagen)</span>
          <input type="number" min={0} max={120} value={r.payment_days} onChange={set("payment_days")} />
        </label>
        <label className="field wide">
          <span>Notities</span>
          <textarea rows={2} value={r.notes} onChange={set("notes")} />
        </label>
      </div>
      <div className="row">
        <button className="btn primary" onClick={save}>
          Opslaan
        </button>
        <button className="btn ghost" onClick={onCancel}>
          <X size={16} aria-hidden /> Annuleren
        </button>
      </div>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

export function Relations() {
  const { backend } = useApp();
  const [showArchived, setShowArchived] = useState(false);
  const relations = usePolled(useCallback(() => backend.relationsList(showArchived), [backend, showArchived]), 60000);
  const [editing, setEditing] = useState<Relation | "new" | null>(null);
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState<"" | RelationKind>("");
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [tab, setTab] = useState<"relaties" | "rfm">("relaties");

  const act = async (f: () => Promise<unknown>, ok: string) => {
    setFeedback(null);
    try {
      const r = await f();
      setFeedback({ ok: true, text: typeof r === "string" ? r : ok });
      await relations.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const q = query.trim().toLowerCase();
  const shown = (relations.data ?? []).filter(
    (r) =>
      (!kind || r.kind === kind || r.kind === "beide") &&
      (!q || [r.name, r.contact, r.email, r.kvk, r.address].some((v) => v.toLowerCase().includes(q))),
  );

  return (
    <div className="stack">
      <div className="row" role="tablist" aria-label="Relaties onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "relaties"}
          className={tab === "relaties" ? "btn primary small" : "btn ghost small"}
          onClick={() => setTab("relaties")}
        >
          <Users size={14} aria-hidden /> Relaties
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "rfm"}
          className={tab === "rfm" ? "btn primary small" : "btn ghost small"}
          onClick={() => setTab("rfm")}
        >
          <Award size={14} aria-hidden /> Klant-RFM &amp; Win-Back Radar
        </button>
      </div>

      {tab === "rfm" ? (
        <CustomerRadarTab />
      ) : (
        <>
          <p className="lead">
            Je klanten en leveranciers op één plek. Offertes, facturen en uren gebruiken deze gegevens, zodat je ze maar één
            keer hoeft in te vullen.
          </p>

      <div className="row between">
        <div className="row">
          <label className="field">
            <span>
              <Search size={12} aria-hidden /> Zoeken
            </span>
            <input aria-label="Zoeken" value={query} onChange={(e) => setQuery(e.target.value)} placeholder="naam, e-mail, KvK…" />
          </label>
          <label className="field">
            <span>Soort</span>
            <select aria-label="Soort filter" value={kind} onChange={(e) => setKind(e.target.value as "" | RelationKind)}>
              <option value="">Alle</option>
              <option value="klant">Klanten</option>
              <option value="leverancier">Leveranciers</option>
            </select>
          </label>
          <label className="row">
            <input type="checkbox" checked={showArchived} onChange={(e) => setShowArchived(e.target.checked)} /> Ook gearchiveerd
          </label>
        </div>
        <div className="row">
          <button
            className="btn ghost"
            onClick={() => act(async () => `${await backend.relationsImport()} klant(en) overgenomen uit je facturen`, "")}
          >
            <Download size={16} aria-hidden /> Klanten uit facturen overnemen
          </button>
          <button className="btn primary" onClick={() => setEditing("new")}>
            <Plus size={16} aria-hidden /> Nieuwe relatie
          </button>
        </div>
      </div>

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {editing && (
        <RelationForm
          key={editing === "new" ? "new" : editing.id}
          initial={editing === "new" ? empty() : editing}
          onCancel={() => setEditing(null)}
          onSave={async (r) => {
            if (editing === "new") await backend.relationCreate(r);
            else await backend.relationUpdate(editing.id, r);
            setEditing(null);
            setFeedback({ ok: true, text: `${r.name.trim()} opgeslagen` });
            await relations.reload();
          }}
        />
      )}

      {!shown.length ? (
        <p className="muted">{relations.data?.length ? "Geen relaties gevonden." : "Nog geen relaties. Voeg er een toe of neem je klanten over uit je facturen."}</p>
      ) : (
        <div className="card">
          <table className="log-table">
            <thead>
              <tr>
                <th>Naam</th>
                <th>Soort</th>
                <th>Contact</th>
                <th>KvK / btw</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {shown.map((r) => (
                <tr key={r.id} className={r.archived ? "muted" : ""}>
                  <td>
                    {r.name}
                    {r.archived && <span className="badge off"> gearchiveerd</span>}
                  </td>
                  <td>{KIND_LABEL[r.kind]}</td>
                  <td>
                    {r.contact && <div>{r.contact}</div>}
                    <div className="muted">{[r.email, r.phone].filter(Boolean).join(" · ")}</div>
                  </td>
                  <td className="muted">{[r.kvk && `KvK ${r.kvk}`, r.vat_id].filter(Boolean).join(" · ")}</td>
                  <td className="nowrap">
                    <button className="btn ghost small" aria-label={`${r.name} bewerken`} onClick={() => setEditing(r)}>
                      <Pencil size={14} aria-hidden />
                    </button>
                    <button
                      className="btn ghost small"
                      aria-label={`${r.name} ${r.archived ? "terughalen" : "archiveren"}`}
                      onClick={() => act(() => backend.relationArchive(r.id, !r.archived), r.archived ? `${r.name} teruggehaald` : `${r.name} gearchiveerd`)}
                    >
                      {r.archived ? <ArchiveRestore size={14} aria-hidden /> : <Archive size={14} aria-hidden />}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
        </>
      )}
    </div>
  );
}
