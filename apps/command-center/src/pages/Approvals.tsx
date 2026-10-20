import { useApp } from "../App";
import { demoApprovals } from "../lib/demo";
import { formatEuro } from "../lib/format";

export function Approvals() {
  const { settings } = useApp();

  return (
    <div className="stack">
      <p className="lead">
        Hier keur je acties van agents goed of af: geld uitgeven, facturen versturen, prijzen wijzigen. Het
        goedkeuringssysteem wordt in Fase 3 gebouwd; tot die tijd zijn de knoppen uitgeschakeld.
      </p>
      {settings?.demo_mode ? (
        demoApprovals.map((a) => (
          <div key={a.id} className="card approval">
            <div>
              <div className="approval-head">
                <span className="badge demo">Voorbeeld</span>
                <span className="muted">{a.agent}-agent</span>
              </div>
              <h3>{a.title}</h3>
              <p className="muted">{a.detail}</p>
              {a.amount !== undefined && (
                <div className="card-note">Extra uitgave: {formatEuro(a.amount)} per dag</div>
              )}
            </div>
            <div className="approval-actions">
              <button className="btn ghost" disabled title="Beschikbaar vanaf Fase 3">
                Afwijzen
              </button>
              <button className="btn primary" disabled title="Beschikbaar vanaf Fase 3">
                Goedkeuren
              </button>
            </div>
          </div>
        ))
      ) : (
        <div className="card empty">Er wachten geen acties op je goedkeuring.</div>
      )}
    </div>
  );
}
