// 3D testen op deze computer (B229). Laat het zelfgemaakte proefpersonage zien via de volledige route van de
// engine: maken → als GLB opslaan → laden → skelet en gezichtsvormen → animatie, met de echte meting erbij.
// Dit is uitdrukkelijk GEEN avatar van ARIA: het is een proef om te zien of 3D op deze computer goed loopt.
import { useFrame } from "@react-three/fiber";
import { useEffect, useMemo, useState } from "react";
import type * as THREE from "three";
import { createAnimator, seedFor } from "../../lib/avatarAnimator";
import { createAnimatedModel, type AnimatedModel } from "../../lib/visual3d/animatedModel";
import { disposeObject, parseGlb } from "../../lib/visual3d/assets";
import type { VisualQuality } from "../../lib/visual3d/quality";
import { buildTestFigure, toGlb } from "../../lib/visual3d/testModel";
import { useEngine, Visual3DCanvas } from "./Visual3DCanvas";

function Figure({ onReady }: { onReady: (can: AnimatedModel["can"]) => void }) {
  const engine = useEngine();
  const [model, setModel] = useState<AnimatedModel | null>(null);
  const face = useMemo(() => createAnimator(seedFor("proef")), []);
  useEffect(() => {
    let alive = true, made: AnimatedModel | null = null, root: THREE.Object3D | null = null;
    const { scene, clips } = buildTestFigure();
    void toGlb(scene, clips)
      .then(parseGlb)
      .then((loaded) => {
        disposeObject(scene);
        if (!alive) return disposeObject(loaded.scene);
        root = loaded.scene;
        made = createAnimatedModel(loaded.scene, loaded.animations);
        made.play("idle");
        onReady(made.can);
        setModel(made);
        engine.setMoving("proef", engine.motion);
        engine.invalidate();
      });
    return () => {
      alive = false;
      engine.setMoving("proef", false);
      made?.dispose();
      if (root) disposeObject(root);
    };
  }, [engine, onReady]);
  useFrame(({ clock }, dt) => {
    if (!model) return;
    model.update(dt);
    // Knipperen, rondkijken en ademen uit de bestaande animator; de mond blijft dicht (er is geen geluid).
    model.applyPose(face.step("rust", clock.elapsedTime, null, engine.motion));
  });
  return model ? <primitive object={model.root} position={[0, -0.9, 0]} /> : null;
}

export default function Engine3DTest({ quality, adaptive, motion, gpuText }: { quality: VisualQuality; adaptive: boolean; motion: boolean; gpuText: string }) {
  const [can, setCan] = useState<AnimatedModel["can"] | null>(null);
  const [why, setWhy] = useState<string | null>(null);
  const ready = useMemo(() => (c: AnimatedModel["can"]) => setCan(c), []);
  return (
    <div className="v3d-test">
      {why ? (
        <p className="small-text">{why}</p>
      ) : (
        <Visual3DCanvas meter quality={quality} adaptive={adaptive} motion={motion} camera={{ position: [0, 0.4, 3.2], fov: 35 }} label="3D-proef: een eenvoudig proefpersonage (geen avatar)" onFail={setWhy}>
          <ambientLight intensity={0.5} />
          <directionalLight position={[2, 3, 2]} intensity={1.2} />
          <hemisphereLight args={[0xbfd4ff, 0x14143a, 0.5]} />
          <Figure onReady={ready} />
        </Visual3DCanvas>
      )}
      <dl className="v3d-test-info">
        <dt>Grafische kaart</dt>
        <dd>{gpuText}</dd>
        <dt>3D-bestand</dt>
        <dd>{can ? `geladen: ${can.clips.length} animatie, ${can.face.length} gezichtsvormen, ${can.head ? "hoofd" : "geen hoofd"}${can.neck ? " en hals" : ""} in het skelet` : "laden…"}</dd>
      </dl>
    </div>
  );
}
