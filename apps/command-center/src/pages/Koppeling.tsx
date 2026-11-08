import { useApp } from "../App";
import { IntegrationConsole } from "../components/IntegrationConsole";
import { N8nPanel } from "../components/N8nPanel";
import { integration } from "../lib/integraties";
import { catalogManifest } from "../lib/appcatalogus";

/**
 * Eén koppeling instellen of beheren (B99). Het midden neemt de stijl van de dienst over; de
 * zijbalk, bovenbalk en ARIA rechts blijven gewoon ARNET. Zonder (geldige) keuze: terug naar
 * het overzicht bij Koppelingen.
 */
export function Koppeling() {
  const { focus, navigate } = useApp();
  const m = focus ? (integration(focus) ?? catalogManifest(focus)) : undefined;
  if (!m) {
    return (
      <div className="card empty">
        <p>Kies eerst een koppeling.</p>
        <button className="btn primary" onClick={() => navigate("apps")}>
          Naar Koppelingen
        </button>
      </div>
    );
  }
  return m.id === "n8n" ? <N8nPanel /> : <IntegrationConsole key={m.id} m={m} />;
}
