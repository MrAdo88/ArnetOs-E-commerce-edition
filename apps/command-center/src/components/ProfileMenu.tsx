import { useState } from "react";
import { useApp } from "../App";
import type { ChatColorsChoice, FontChoice, ReadingSpaceChoice, ThemeChoice } from "../lib/types";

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

/** Profiel (avatar rechtsboven, B92): modus, licht/donker, dichtheid en beweging (B73). */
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
          <Segmented label="Tekstgrootte" value={weergave.text_size ?? "groot"} options={[["normaal", "Normaal"], ["groot", "Groot (aanbevolen)"], ["extra", "Extra groot"]]} onChange={(text_size) => setWeergave({ text_size })} />
          <Segmented<FontChoice> label="Lettertype" value={weergave.font_family ?? "inter"} options={[["inter", "Inter"], ["atkinson", "Atkinson"], ["lexend", "Lexend"], ["jakarta", "Jakarta"], ["systeem", "Systeem"]]} onChange={(font_family) => setWeergave({ font_family })} />
          <Segmented<ReadingSpaceChoice> label="Leesruimte" value={weergave.reading_space ?? "ruim"} options={[["ruim", "Ruim"], ["normaal", "Normaal"]]} onChange={(reading_space) => setWeergave({ reading_space })} />
          <Segmented<ChatColorsChoice> label="Chat-kleuren" value={weergave.chat_colors ?? "neon"} options={[["neon", "ARNET Neon"], ["contrast", "Hoog contrast"], ["rustig", "Rustig"]]} onChange={(chat_colors) => setWeergave({ chat_colors })} />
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
      <button className="profile avatar-btn" onClick={() => setOpen(!open)} aria-expanded={open} aria-label={`Profiel en weergave: ${name}`} title={`${name} · ${simple ? "Eenvoudig" : "Professioneel"}`}>
        <span className="avatar-me" aria-hidden>
          {initials(name)}
        </span>
      </button>
    </div>
  );
}
