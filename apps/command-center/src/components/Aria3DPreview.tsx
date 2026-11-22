// Voorbeeld van ARIA 3D (GLB-model) bij Instellingen → Weergave: draai haar 360° rond, wissel tussen
// portret en hele figuur en bekijk hoe ze op elke echte toestand reageert.
import { lazy, Suspense, useState } from "react";
import type { AvatarActivity } from "../lib/avatarAnimator";
import type { VisualQualityChoice } from "../lib/visual3d/quality";
import type { Aria3DModelInfo } from "./visual3d/Aria3DModelView";

const Aria3DModelView = lazy(() => import("./visual3d/Aria3DModelView"));

const DEMOS: { id: string; label: string; status: AvatarActivity }[] = [
  { id: "rust", label: "Rust", status: "rust" },
  { id: "luistert", label: "Luistert", status: "luistert" },
  { id: "denkt", label: "Denkt na", status: "denkt" },
  { id: "spreekt", label: "Spreekt", status: "spreekt" },
  { id: "bezig", label: "Voert taak uit", status: "bezig" },
  { id: "voltooid", label: "Klaar", status: "voltooid" },
  { id: "wacht", label: "Wacht op jou", status: "wacht" },
  { id: "fout", label: "Let op", status: "fout" },
];

export function Aria3DPreview({
  name,
  animated,
  qualityChoice = "auto",
}: {
  name: string;
  animated: boolean;
  qualityChoice?: VisualQualityChoice;
}) {
  const [status, setStatus] = useState<AvatarActivity>("rust");
  const [framing, setFraming] = useState<"portrait" | "full">("full");
  const [info, setInfo] = useState<Aria3DModelInfo | null>(null);

  return (
    <div className="aria-2d5-preview aria-3d-preview" role="region" aria-label={`Voorbeeld van ${name} in 3D`}>
      <Suspense fallback={<div className="aria-3d-stage is-full muted small-text">3D-model laden…</div>}>
        <Aria3DModelView
          status={status}
          animated={animated}
          framing={framing}
          interactive
          qualityChoice={qualityChoice}
          meter
          name={name}
          onInfo={setInfo}
        />
      </Suspense>
      <div className="aria-2d5-preview-side">
        <p className="small-text">
          <strong>{name} 3D-model (GLB)</strong> — sleep met je muis om haar 360° te draaien; dubbelklik zet haar weer recht.
        </p>
        <div className="aria-2d5-preview-btns">
          <button
            type="button"
            className={`btn small${framing === "portrait" ? " primary" : " ghost"}`}
            aria-pressed={framing === "portrait"}
            onClick={() => setFraming("portrait")}
          >
            Portret (balk)
          </button>
          <button
            type="button"
            className={`btn small${framing === "full" ? " primary" : " ghost"}`}
            aria-pressed={framing === "full"}
            onClick={() => setFraming("full")}
          >
            Hele figuur
          </button>
        </div>
        <div className="aria-2d5-preview-btns" role="group" aria-label="Toestand testen">
          {DEMOS.map((d) => (
            <button
              key={d.id}
              type="button"
              className={`btn small${status === d.status ? " primary" : " ghost"}`}
              aria-pressed={status === d.status}
              onClick={() => setStatus(d.status)}
            >
              {d.label}
            </button>
          ))}
        </div>
        {info && (
          <p className="muted small-text" style={{ marginTop: 8 }}>
            Model geladen ({info.triangles.toLocaleString("nl-NL")} driehoeken) ·{" "}
            {info.capabilities.head || info.capabilities.neck
              ? "skelet actief"
              : "houding- en spraakgloed actief (nog geen botten/lip-sync in dit GLB)"}
            {info.capabilities.clips.length > 0 ? ` · ${info.capabilities.clips.length} animaties` : ""}
            {info.capabilities.face.length > 0 ? ` · ${info.capabilities.face.length} gezichtsvormen` : ""}.
          </p>
        )}
      </div>
    </div>
  );
}
