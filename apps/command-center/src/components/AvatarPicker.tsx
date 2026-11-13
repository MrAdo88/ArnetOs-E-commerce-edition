import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { AVATAR_PRESETS, AVATAR_STYLES, getAvatarPreset, type AvatarGender, type AvatarStyle } from "../lib/avatarCatalog";
import { AvatarPortrait } from "./AvatarPortrait";
import { Avatar3DView } from "./Avatar3DView";
import type { AvatarActivity } from "../lib/avatarAnimator";
import "./AvatarPicker.css";

/** Voorbeeld van hoe de avatar reageert. "Spreekt" ontbreekt bewust: de mond beweegt alleen op echt geluid. */
const DEMO: [AvatarActivity, string][] = [["rust", "Rust"], ["luistert", "Luistert"], ["denkt", "Denkt na"], ["bezig", "Is bezig"], ["voltooid", "Klaar"], ["wacht", "Wacht op jou"], ["fout", "Let op"]];

export interface AvatarPickerProps {
  value: string;
  onChoose: (avatarId: string) => void;
  onCancel: () => void;
}

/** De keuze wordt pas definitief als het agentprofiel of de wizard wordt opgeslagen. */
export function AvatarPicker({ value, onChoose, onCancel }: AvatarPickerProps) {
  const [selected, setSelected] = useState(value);
  const [gender, setGender] = useState<"alle" | AvatarGender>("alle");
  const [style, setStyle] = useState<"alle" | AvatarStyle>("alle");
  const [demo, setDemo] = useState<AvatarActivity>("rust");
  const dialog = useRef<HTMLElement>(null);
  useEffect(() => { dialog.current?.focus(); }, []);
  const matches = AVATAR_PRESETS.filter((a) => (gender === "alle" || a.gender === gender) && (style === "alle" || a.style === style));
  const current = getAvatarPreset(selected);

  const keyboard = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") { event.stopPropagation(); onCancel(); return; }
    if (event.key !== "Tab") return;
    const buttons = dialog.current?.querySelectorAll<HTMLElement>('button:not([disabled]), select:not([disabled])');
    if (!buttons?.length) return;
    const first = buttons[0], last = buttons[buttons.length - 1];
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
  };

  return (
    <div className="avatar-picker-backdrop" onMouseDown={(e) => { if (e.currentTarget === e.target) onCancel(); }}>
      <section ref={dialog} tabIndex={-1} onKeyDown={keyboard} role="dialog" aria-modal="true" aria-label="Kies jouw ARNET-avatar" className="avatar-picker-panel">
        <header className="avatar-picker-top">
          <div><h2>Kies jouw avatar</h2><p className="muted">26 gratis personages voor iedere ARNET-agent.</p></div>
          <button type="button" className="btn ghost" onClick={onCancel} aria-label="Avatarselectie sluiten">Sluiten</button>
        </header>
        <p className="small-text muted">Kies een personage; het grote voorbeeld beweegt echt (ademen, knipperen, kijken, uitdrukkingen).</p>
        {current && (
          <div className="avatar-picker-stage" aria-label="3D-preview van geselecteerde avatar">
            <Avatar3DView avatarId={current.id} size={180} status={demo} />
            <div><b>{current.name} · live 3D</b><p className="small-text muted">{current.description}</p><p className="small-text muted">Draait op je eigen computer, zonder AI-kosten. Op een trage computer zie je een eenvoudiger versie.</p>
              <div className="avatar-picker-demo" role="group" aria-label="Bekijk hoe de avatar reageert">
                {DEMO.map(([id, label]) => (
                  <button key={id} type="button" className={"btn small " + (demo === id ? "primary" : "ghost")} aria-pressed={demo === id} onClick={() => setDemo(id)}>{label}</button>
                ))}
              </div>
            </div>
          </div>
        )}
        <div className="avatar-picker-filters">
          <div className="avatar-picker-genders" aria-label="Presentatie">
            {(["alle", "man", "vrouw"] as const).map((g) => (
              <button key={g} type="button" className={"btn " + (gender === g ? "primary" : "ghost")} aria-pressed={gender === g} onClick={() => setGender(g)}>
                {g === "alle" ? "Iedereen" : g === "man" ? "Mannelijk" : "Vrouwelijk"}
              </button>
            ))}
          </div>
          <label>Stijl
            <select aria-label="Avatarstijl" value={style} onChange={(e) => setStyle(e.target.value as "alle" | AvatarStyle)}>
              <option value="alle">Alle stijlen</option>
              {AVATAR_STYLES.map((s) => <option key={s} value={s}>{s[0].toUpperCase() + s.slice(1)}</option>)}
            </select>
          </label>
        </div>
        <div className="avatar-picker-scroll">
          <div className="avatar-picker-grid">
            {matches.map((a) => (
              <button key={a.id} type="button" aria-label={"Selecteer " + a.name} aria-pressed={selected === a.id}
                className={"avatar-picker-card" + (selected === a.id ? " selected" : "")} onClick={() => setSelected(a.id)}>
                <AvatarPortrait avatarId={a.id} size={104} />
                <b>{a.name}</b>
                <span>{a.role}</span>
                <small>{a.description}</small>
              </button>
            ))}
          </div>
          {matches.length === 0 && <p>Geen avatars met dit filter. Kies een andere stijl.</p>}
        </div>
        <footer className="avatar-picker-footer">
          <div className="avatar-picker-choice">
            {current && <AvatarPortrait avatarId={current.id} size={42} />}
            <span>{current ? "Gekozen: " + current.name : "Bestaand standaardportret"}</span>
          </div>
          <div className="avatar-picker-actions">
            <button className="btn ghost" type="button" onClick={() => setSelected("")}>Standaardportret</button>
            <button className="btn primary" type="button" onClick={() => onChoose(selected)}>Keuze bewaren</button>
          </div>
        </footer>
      </section>
    </div>
  );
}
