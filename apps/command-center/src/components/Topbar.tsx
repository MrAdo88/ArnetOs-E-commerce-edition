import { Bell, Moon, Search, Sun } from "lucide-react";
import { useApp } from "../App";
import { EmergencyButton } from "./EmergencyButton";

/** Ctrl + K op Windows en Linux, ⌘ K op de Mac. */
export const searchShortcut = () => (typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform) ? "⌘ K" : "Ctrl + K");

/** Bovenbalk (B73): zoeken, meldingen, licht/donker, demo-label en altijd de noodstop. */
export function Topbar() {
  const { settings, pendingApprovals, navigate, weergave, setWeergave, openSearch } = useApp();
  const dark = weergave.theme === "donker" || (weergave.theme === "systeem" && document.documentElement.dataset.kleur !== "licht");
  const waiting = pendingApprovals ?? 0;

  return (
    <header className="topbar">
      <button className="search-trigger" onClick={openSearch} aria-label={`Zoeken in ARNET (${searchShortcut()})`}>
        <Search size={17} aria-hidden />
        <span>Zoek alles… (applicaties, agents, instellingen…)</span>
        <kbd>{searchShortcut()}</kbd>
      </button>
      <div className="topbar-right">
        {settings?.demo_mode && <span className="badge demo">Demo-modus</span>}
        <button
          className="icon-btn"
          onClick={() => navigate(waiting ? "approvals" : "notifications")}
          aria-label={waiting ? `Meldingen: ${waiting} wachten op jouw goedkeuring` : "Meldingen"}
          title={waiting ? `${waiting} wachten op jouw goedkeuring` : "Meldingen"}
        >
          <Bell size={19} aria-hidden />
          {waiting > 0 && (
            <span className="dot" aria-hidden>
              {waiting > 9 ? "9+" : waiting}
            </span>
          )}
        </button>
        <button
          className="icon-btn"
          onClick={() => setWeergave({ theme: dark ? "licht" : "donker" })}
          aria-label={dark ? "Licht thema" : "Donker thema"}
          title={dark ? "Licht thema" : "Donker thema"}
        >
          {dark ? <Sun size={19} aria-hidden /> : <Moon size={19} aria-hidden />}
        </button>
        <EmergencyButton />
      </div>
    </header>
  );
}
