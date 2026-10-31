import { useCallback } from "react";
import { CalendarDays, FolderGit2, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";

/**
 * Projecten (B73): de projecten uit de verschillende onderdelen op één plek. Geen eigen opslag;
 * elk project opent in het onderdeel waar het hoort (Creative Studio, contentkalender, Developer).
 */
export function Projects() {
  const { backend, navigate, edition, allPages } = useApp();
  const creative = usePolled(useCallback(() => backend.creativeProjects(), [backend]), 30000);
  const weeks = usePolled(useCallback(() => backend.contentWeeks(), [backend]), 30000);
  const dev = usePolled(useCallback(() => (edition?.id === "developer" ? backend.devOverview() : Promise.resolve(null)), [backend, edition?.id]), 30000);

  const creativeList = creative.data ?? [];
  const weekList = weeks.data ?? [];
  const devList = dev.data?.projects ?? [];
  const empty = creative.data && weeks.data && creativeList.length === 0 && weekList.length === 0 && devList.length === 0;

  return (
    <div className="stack">
      <p className="lead">Al je projecten op één plek. Een project opent in het onderdeel waar het hoort.</p>
      {empty && (
        <div className="card empty">
          Nog geen projecten. Begin er een in de{" "}
          <button className="link" onClick={() => navigate("creative")}>
            Creative Studio
          </button>{" "}
          of maak een contentweek bij{" "}
          <button className="link" onClick={() => navigate("marketing")}>
            Marketing
          </button>
          .
        </div>
      )}
      {creativeList.length > 0 && (
        <section>
          <h2 className="section-title">
            <Sparkles size={15} aria-hidden /> Creative Studio
          </h2>
          <div className="grid three">
            {creativeList.map((p) => (
              <button key={p.id} className="card card-button" onClick={() => navigate("creative", `project:${p.id}`)}>
                <b>{p.name}</b>
                <span className="card-note">{p.brief || "Geen omschrijving"}</span>
                <span className="card-note">Bijgewerkt {formatDateTime(p.updated_at)}</span>
              </button>
            ))}
          </div>
        </section>
      )}
      {weekList.length > 0 && allPages.includes("marketing") && (
        <section>
          <h2 className="section-title">
            <CalendarDays size={15} aria-hidden /> Contentkalender
          </h2>
          <div className="grid three">
            {weekList.map((monday) => (
              <button key={monday} className="card card-button" onClick={() => navigate("marketing")}>
                <b>Week van {monday}</b>
                <span className="card-note">Contentweek · openen bij Marketing</span>
              </button>
            ))}
          </div>
        </section>
      )}
      {devList.length > 0 && (
        <section>
          <h2 className="section-title">
            <FolderGit2 size={15} aria-hidden /> Code-projecten
          </h2>
          <div className="grid three">
            {devList.map((p) => (
              <div key={p.path} className="card">
                <b>{p.name}</b>
                <span className="card-note">
                  {p.branch ?? "geen git"}
                  {p.changes ? ` · ${p.changes} gewijzigd` : ""}
                </span>
              </div>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
