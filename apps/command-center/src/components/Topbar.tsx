import { useState } from "react";
import { Bell, CircleQuestionMark, Search, Settings, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { EmergencyButton } from "./EmergencyButton";
import { ProfileMenu } from "./ProfileMenu";
import { Logo } from "./Sidebar";

/** Ctrl + K op Windows en Linux, ⌘ K op de Mac. */
export const searchShortcut = () => (typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform) ? "⌘ K" : "Ctrl + K");

/** Korte uitleg in gewone taal (de help-knop). */
function Help({ onClose }: { onClose: () => void }) {
  const { weergave } = useApp();
  return (
    <div className="dialog-backdrop" onClick={onClose}>
      <div className="dialog help-dialog" role="dialog" aria-modal="true" aria-labelledby="help-title" onClick={(e) => e.stopPropagation()}>
        <h2 id="help-title">Hoe werkt ARNET?</h2>
        <ul className="help-list">
          <li>
            <b>Vraag het {weergave.assistant_name}.</b> Rechts staat {weergave.assistant_name}, de leider van je AI-team. Typ of praat; zij zet zo nodig een specialist aan het werk.
          </li>
          <li>
            <b>Zoeken ({searchShortcut()}).</b> Vind elke app, agent of instelling op naam.
          </li>
          <li>
            <b>Klik op een agent</b> om rechtstreeks met die agent te praten. Terug naar {weergave.assistant_name} via "Terug".
          </li>
          <li>
            <b>Goedkeuringen.</b> Betalen, versturen en publiceren gebeurt nooit vanzelf: dat wacht bij Mijn Werk → Goedkeuringen op jou.
          </li>
          <li>
            <b>Noodstop.</b> Rode knop bovenaan: alle agents stoppen direct.
          </li>
        </ul>
        <div className="dialog-actions">
          <button className="btn primary" onClick={onClose}>
            Begrepen
          </button>
        </div>
      </div>
    </div>
  );
}

/** Bovenbalk (B92): logo en versie, Command Workspace, zoeken/opdracht, noodstop, meldingen, help, instellingen, profiel. */
export function Topbar() {
  const { settings, pendingApprovals, navigate, openSearch, appVersion, page } = useApp();
  const [help, setHelp] = useState(false);
  const waiting = pendingApprovals ?? 0;

  return (
    <header className="topbar">
      <button className="brand" onClick={() => navigate("dashboard")} aria-label="ARNET OS, naar het dashboard">
        <Logo size={40} />
        <span className="brand-name">ARNET OS</span>
        {appVersion && <span className="brand-ver">v{appVersion}</span>}
      </button>
      <button className={`cw-chip${page === "dashboard" ? " on" : ""}`} onClick={() => navigate("dashboard")} aria-current={page === "dashboard" ? "page" : undefined}>
        Command Workspace
      </button>
      <button className="search-trigger" onClick={openSearch} aria-label={`Zoeken in ARNET (${searchShortcut()})`}>
        <Search size={18} aria-hidden />
        <span>
          <b>Zoek</b>, vraag of geef een opdracht… (bijv. "Maak een webshop", "Analyseer mijn sales", "Laat mijn agents werken")
        </span>
        <Sparkles size={18} className="search-spark" aria-hidden />
      </button>
      <div className="topbar-right">
        {settings?.demo_mode && <span className="badge demo">Demo-modus</span>}
        <EmergencyButton />
        <button
          className="icon-btn"
          onClick={() => navigate(waiting ? "approvals" : "notifications")}
          aria-label={waiting ? `Meldingen: ${waiting} wachten op jouw goedkeuring` : "Meldingen"}
          title={waiting ? `${waiting} wachten op jouw goedkeuring` : "Meldingen"}
        >
          <Bell size={21} aria-hidden />
          {waiting > 0 && (
            <span className="dot" aria-hidden>
              {waiting > 9 ? "9+" : waiting}
            </span>
          )}
        </button>
        <button className="icon-btn hide-small" onClick={() => setHelp(true)} aria-label="Hulp" title="Hulp">
          <CircleQuestionMark size={21} aria-hidden />
        </button>
        <button className={`icon-btn hide-small${page === "settings" ? " on" : ""}`} onClick={() => navigate("settings")} aria-label="Instellingen" title="Instellingen">
          <Settings size={21} aria-hidden />
        </button>
        <ProfileMenu />
      </div>
      {help && <Help onClose={() => setHelp(false)} />}
    </header>
  );
}
