import { setPortraitMode } from "../lib/aria25d/preference";
// Avatar kiezen bij het eerste gebruik (B110): man of vrouw, de personages (de aanbevolen avatar
// van je editie voorop), een bewegend voorbeeld en de aanpas-studio. Kiezen bewaart meteen in de
// weergave-instellingen; later wijzigen kan bij Instellingen → Weergave.
import { useState } from "react";
import { useApp } from "../App";
import { getAvatarPreset, type AvatarGender } from "../lib/avatarCatalog";
import { avatarsFor, editionAvatars } from "../lib/avatarEditions";
import { Avatar3DView } from "./Avatar3DView";
import { AvatarPortrait } from "./AvatarPortrait";
import { AvatarStudio } from "./AvatarStudio";
import "./AvatarPicker.css";

export function AriaAvatarWizard() {
  const { weergave, setWeergave, edition } = useApp();
  const current = getAvatarPreset(weergave.aria_avatar);
  const [gender, setGender] = useState<AvatarGender>(current?.gender ?? "vrouw");
  const [studio, setStudio] = useState(false);
  const name = weergave.assistant_name || "ARIA";
  const recommended = editionAvatars(edition?.id)[gender];
  const custom = weergave.avatar_custom?.aria;

  const choose = (id: string) => {
    // Een ander personage begint zonder de aanpassingen van het vorige.
    const all = { ...(weergave.avatar_custom ?? {}) };
    if (id !== weergave.aria_avatar) delete all.aria;
    setWeergave({ aria_avatar: id, avatar_custom: all });
    setPortraitMode(id ? "3d" : null);
  };

  return (
    <section className="aria-wizard" aria-label={`Avatar van ${name} kiezen`}>
      <h3 className="onb-q">Hoe ziet {name} eruit?</h3>
      <p className="small-text muted">Kies een personage. Je kunt dit later altijd veranderen bij Instellingen → Weergave.</p>
      <div className="avatar-picker-genders" role="group" aria-label="Man of vrouw">
        {(["vrouw", "man"] as const).map((g) => (
          <button key={g} type="button" className={"btn " + (gender === g ? "primary" : "ghost")} aria-pressed={gender === g} onClick={() => setGender(g)}>
            {g === "man" ? "Man" : "Vrouw"}
          </button>
        ))}
      </div>
      <div className="aria-wizard-body">
        <div className="aria-wizard-grid">
          {avatarsFor(edition?.id, gender).map((a) => (
            <button key={a.id} type="button" className={"aria-wizard-card" + (current?.id === a.id ? " selected" : "")} aria-pressed={current?.id === a.id} aria-label={`Kies ${a.name}`} onClick={() => choose(a.id)}>
              <AvatarPortrait avatarId={a.id} size={64} />
              <b>{a.name}</b>
              {a.id === recommended && <small>Past bij {edition?.name ?? "jouw editie"}</small>}
            </button>
          ))}
        </div>
        <div className="aria-wizard-stage">
          {current ? (
            <>
              <Avatar3DView avatarId={current.id} size={180} status="luistert" custom={custom} animated={weergave.avatar_motion && weergave.motion} />
              <b>{current.name}</b>
              <button type="button" className="btn" onClick={() => setStudio(true)}>Uiterlijk aanpassen</button>
              <button type="button" className="btn ghost small" onClick={() => choose("")}>Toch het vaste portret</button>
            </>
          ) : (
            <p className="small-text muted">Nog niets gekozen: {name} houdt het vaste portret.</p>
          )}
        </div>
      </div>
      {studio && current && (
        <AvatarStudio
          avatarId={current.id}
          name={name}
          value={custom}
          onCancel={() => setStudio(false)}
          onSave={(c) => {
            const all = { ...(weergave.avatar_custom ?? {}) };
            if (c) all.aria = c;
            else delete all.aria;
            setWeergave({ avatar_custom: all });
            setStudio(false);
          }}
        />
      )}
    </section>
  );
}

