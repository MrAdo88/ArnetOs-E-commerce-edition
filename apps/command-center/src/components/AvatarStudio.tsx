// Aanpas-studio (B109): je past een gekozen personage aan met grote, duidelijke knoppen en ziet
// het meteen bewegen. Niets wordt bewaard tot je op "Bewaren" tikt. Alles is alleen uiterlijk.
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { isCustomized, NO_CUSTOM } from "../lib/avatarLooks";
import type { AvatarActivity } from "../lib/avatarAnimator";
import type { AvatarCustom } from "../lib/types";
import { Avatar3DView } from "./Avatar3DView";
import "./AvatarPicker.css";

export const STUDIO_COLORS = {
  skin: ["#f6d7c0", "#ecc19c", "#d7a27e", "#c78f70", "#a66a4c", "#8a5136", "#603e2c", "#3f2a20"],
  hair: ["#15161c", "#3a241d", "#6a4a32", "#a8743f", "#d8b48a", "#b93a2e", "#c8cedc", "#f2f2f6", "#3b6fd6", "#8a5fd0", "#e36fa8", "#2fb59a"],
  eye: ["#3a2416", "#6b4a2a", "#5b7f4a", "#4f93a8", "#4e86b8", "#7a8590", "#8a5fd0"],
  cloth: ["#292d41", "#1b4c63", "#3b6874", "#435369", "#6345a1", "#8b3a62", "#a83b3b", "#c07a2c", "#2f7d4f", "#e9e9ee", "#15161c"],
  accent: ["#74b1ff", "#2be2ca", "#ad80ff", "#ff7ab8", "#ffb84d", "#9ae6d1", "#ff5d5d", "#ffffff"],
} as const;

const HAIR_STYLES: [AvatarCustom["hair_style"], string][] = [["short", "Kort"], ["long", "Lang"], ["curly", "Krullen"], ["braids", "Vlechten"], ["bun", "Knot"], ["hijab", "Hoofddoek"]];
const OUTFITS = ["Pak", "Hoodie", "T-shirt", "Coltrui", "Tech-jack"];
const BEARDS = ["Geen", "Stoppels", "Vol"];
const DEMO: [AvatarActivity, string][] = [["rust", "Rust"], ["luistert", "Luistert"], ["denkt", "Denkt na"], ["voltooid", "Blij"], ["wacht", "Wacht op jou"]];

export interface AvatarStudioProps {
  avatarId: string;
  /** Voor wie (in de titel), bijv. "ARIA". */
  name: string;
  value?: AvatarCustom | null;
  /** null = alles zoals het personage (niets aangepast). */
  onSave: (custom: AvatarCustom | null) => void;
  onCancel: () => void;
}

export function AvatarStudio({ avatarId, name, value, onSave, onCancel }: AvatarStudioProps) {
  const preset = getAvatarPreset(avatarId);
  const [c, setC] = useState<AvatarCustom>({ ...NO_CUSTOM, ...(value ?? {}) });
  const [demo, setDemo] = useState<AvatarActivity>("rust");
  const dialog = useRef<HTMLElement>(null);
  useEffect(() => { dialog.current?.focus(); }, []);
  if (!preset) return null;
  const set = (patch: Partial<AvatarCustom>) => setC((old) => ({ ...old, ...patch }));
  const keyboard = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") { event.stopPropagation(); onCancel(); }
  };

  const swatches = (label: string, field: "skin" | "hair" | "eye" | "cloth" | "accent") => (
    <fieldset className="studio-group">
      <legend>{label}</legend>
      <div className="studio-swatches">
        {STUDIO_COLORS[field].map((hex, i) => (
          <button key={hex} type="button" className={"studio-swatch" + (c[field].toLowerCase() === hex ? " on" : "")} style={{ background: hex }}
            aria-label={`${label} ${i + 1}`} aria-pressed={c[field].toLowerCase() === hex} onClick={() => set({ [field]: c[field].toLowerCase() === hex ? "" : hex })} />
        ))}
      </div>
    </fieldset>
  );
  const choices = (label: string, options: string[], current: number, pickValue: (i: number) => void) => (
    <fieldset className="studio-group">
      <legend>{label}</legend>
      <div className="studio-choices">
        {options.map((o, i) => (
          <button key={o} type="button" className={"btn small " + (current === i ? "primary" : "ghost")} aria-pressed={current === i} aria-label={`${label}: ${o}`} onClick={() => pickValue(current === i ? -1 : i)}>{o}</button>
        ))}
      </div>
    </fieldset>
  );
  const toggle = (label: string, field: "glasses" | "headphones" | "earrings") => (
    <button type="button" className={"btn small " + (c[field] === 1 ? "primary" : "ghost")} aria-pressed={c[field] === 1} onClick={() => set({ [field]: c[field] === 1 ? 0 : 1 })}>{label}</button>
  );

  return (
    <div className="avatar-picker-backdrop" onMouseDown={(e) => { if (e.currentTarget === e.target) onCancel(); }}>
      <section ref={dialog} tabIndex={-1} onKeyDown={keyboard} role="dialog" aria-modal="true" aria-label={`Avatar van ${name} aanpassen`} className="avatar-picker-panel avatar-studio">
        <header className="avatar-picker-top">
          <div><h2>{preset.name} aanpassen</h2><p className="muted">Tik op wat je mooi vindt. Je ziet het meteen. Nog een keer tikken zet het terug.</p></div>
          <button type="button" className="btn ghost" onClick={onCancel} aria-label="Aanpas-studio sluiten">Sluiten</button>
        </header>
        <div className="avatar-studio-body">
          <div className="avatar-studio-stage" aria-label="Live voorbeeld">
            <Avatar3DView avatarId={preset.id} size={220} status={demo} custom={c} />
            <div className="avatar-picker-demo" role="group" aria-label="Bekijk hoe de avatar reageert">
              {DEMO.map(([id, label]) => (
                <button key={id} type="button" className={"btn small " + (demo === id ? "primary" : "ghost")} aria-pressed={demo === id} onClick={() => setDemo(id)}>{label}</button>
              ))}
            </div>
          </div>
          <div className="avatar-studio-options">
            {swatches("Huid", "skin")}
            {choices("Kapsel", HAIR_STYLES.map((h) => h[1]), HAIR_STYLES.findIndex((h) => h[0] === c.hair_style), (i) => set({ hair_style: i < 0 ? "" : HAIR_STYLES[i][0], hair_variant: -1 }))}
            {choices("Kapselvorm", ["1", "2", "3", "4"], c.hair_variant, (i) => set({ hair_variant: i }))}
            {swatches("Haarkleur", "hair")}
            {swatches("Ogen", "eye")}
            {choices("Kleding", OUTFITS, c.outfit, (i) => set({ outfit: i }))}
            {swatches("Kleur van de kleding", "cloth")}
            {swatches("Accentkleur", "accent")}
            {choices("Baard", BEARDS, c.beard, (i) => set({ beard: i }))}
            <fieldset className="studio-group">
              <legend>Extra</legend>
              <div className="studio-choices">{toggle("Bril", "glasses")}{toggle("Koptelefoon", "headphones")}{toggle("Oorbellen", "earrings")}</div>
            </fieldset>
          </div>
        </div>
        <footer className="avatar-picker-footer">
          <button className="btn ghost" type="button" onClick={() => setC({ ...NO_CUSTOM })}>Alles terugzetten</button>
          <div className="avatar-picker-actions">
            <button className="btn ghost" type="button" onClick={onCancel}>Annuleren</button>
            <button className="btn primary" type="button" onClick={() => onSave(isCustomized(c) ? c : null)}>Bewaren</button>
          </div>
        </footer>
      </section>
    </div>
  );
}
