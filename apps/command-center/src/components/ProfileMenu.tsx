import { useState } from "react";
import { ChevronUp } from "lucide-react";
import { useApp } from "../App";
import type { ThemeChoice } from "../lib/types";

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "A";
  return (parts.length === 1 ? parts[0].slice(0, 2) : parts[0][0] + parts[parts.length - 1][0]).toUpperCase();
}

/** Keuze uit een paar knoppen (bijv. Eenvoudig / Professioneel). */
export function Segmented<T extends string>(props: { label: string; value: T; options: [T, string][]; onChange: (v: T) => void }) {
  return (
    <div role="group" aria-label={props.label}>
      <div className="card-label">{props.label}</div>
      <div className="seg">
        {props.options.map(([v, text]) => (
          <button key={v} type="button" aria-pressed={props.value === v} onClick={() => props.onChange(v)}>
            {text}
          </button>
        ))}
      </div>
    </div>
  );
}

/** Profiel onderaan de zijbalk: modus, licht/donker, dichtheid en beweging (B73). */
export function ProfileMenu() {
  const { settings, weergave, setWeergave, setSimple, navigate } = useApp();
  const [open, setOpen] = useState(false);
  const name = weergave.display_name || settings?.company_name || "Jij";
  const simple = settings?.simple_view ?? false;

  return (
    <div className="profile-wrap">
      {open && (
        <div className="profile-menu" role="dialog" aria-label="Weergave">
          <Segmented label="Modus" value={simple ? "eenvoudig" : "pro"} options={[["eenvoudig", "Eenvoudig"], ["pro", "Professioneel"]]} onChange={(v) => void setSimple(v === "eenvoudig")} />
          <Segmented<ThemeChoice> label="Thema" value={weergave.theme} options={[["donker", "Donker"], ["licht", "Licht"], ["systeem", "Systeem"]]} onChange={(theme) => setWeergave({ theme })} />
          <Segmented label="Ruimte" value={weergave.density} options={[["ruim", "Ruim"], ["compact", "Compact"]]} onChange={(density) => setWeergave({ density })} />
          <Segmented label="Beweging" value={weergave.motion ? "aan" : "uit"} options={[["aan", "Aan"], ["uit", "Uit"]]} onChange={(v) => setWeergave({ motion: v === "aan" })} />
          <Segmented label="Avataranimaties" value={weergave.avatar_motion ? "aan" : "uit"} options={[["aan", "Aan"], ["uit", "Uit"]]} onChange={(v) => setWeergave({ avatar_motion: v === "aan" })} />
          <button
            className="btn ghost small"
            onClick={() => {
              setOpen(false);
              navigate("settings", "weergave");
            }}
          >
            Meer weergave-instellingen
          </button>
        </div>
      )}
      <button className="profile" onClick={() => setOpen(!open)} aria-expanded={open} aria-label={`Profiel en weergave: ${name}`} title={name}>
        <span className="avatar-me" aria-hidden>
          {initials(name)}
        </span>
        <span className="profile-text">
          <b>{name}</b>
          <small>{simple ? "Eenvoudig" : "Professioneel"}</small>
        </span>
        <ChevronUp size={16} className="profile-text" aria-hidden style={{ marginLeft: "auto", transform: open ? "none" : "rotate(180deg)" }} />
      </button>
    </div>
  );
}
