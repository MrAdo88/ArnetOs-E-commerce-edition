// ARIA 3D (B229) — het echte 3D-model van ARIA (public/aria3d/aria.glb) op de gedeelde Visual Engine 3D
// (Three.js + React Three Fiber, geen tweede engine). Gebruikt dezelfde echte toestanden en animator als
// ARIA 2.5D. Zitten er botten/gezichtsvormen in het .glb-bestand, dan worden die automatisch aangestuurd;
// anders beweegt het hele model rustig en eerlijk mee (ademen, kijken, draaien en een toestandsgloed).
import { useFrame, useThree } from "@react-three/fiber";
import { Suspense, useCallback, useEffect, useMemo, useRef, useState } from "react";
import * as THREE from "three";
import { createAnimator, seedFor, type AvatarActivity } from "../../lib/avatarAnimator";
import type { Viseme } from "../../lib/viseme";
import { createAnimatedModel, type AnimatedModel, type ModelCapabilities } from "../../lib/visual3d/animatedModel";
import { acquireModel, releaseModel } from "../../lib/visual3d/assets";
import { detectGpu } from "../../lib/visual3d/capability";
import { resolveQuality, type VisualQualityChoice } from "../../lib/visual3d/quality";
import { useEngine, Visual3DCanvas } from "./Visual3DCanvas";

export const ARIA_3D_URL_PATH = "aria3d/aria.glb";

/** Kies de passende skelet-animatie uit het GLB bij ARIA's echte toestand. */
export function pickClipForStatus(status: AvatarActivity, clips: string[]): string | null {
  if (clips.length === 0) return null;
  const find = (re: RegExp) => clips.find((c) => re.test(c));
  if (status === "spreekt") return find(/prat|talk|speak/i) ?? find(/rust|idle/i) ?? clips[0];
  if (status === "denkt" || status === "bezig") return find(/denk|think|work/i) ?? find(/rust|idle/i) ?? clips[0];
  if (status === "luistert") return find(/luister|listen/i) ?? find(/rust|idle/i) ?? clips[0];
  if (status === "voltooid") return find(/klaar|blij|wave|happy/i) ?? find(/rust|idle/i) ?? clips[0];
  return find(/rust|idle/i) ?? clips[0];
}

export interface Aria3DModelInfo {
  capabilities: ModelCapabilities;
  triangles: number;
}

export interface Aria3DModelViewProps {
  status: AvatarActivity;
  animated?: boolean;
  audioLevel?: () => number | null;
  audioViseme?: () => Viseme | null;
  framing?: "portrait" | "full";
  interactive?: boolean;
  qualityChoice?: VisualQualityChoice;
  meter?: boolean;
  name?: string;
  className?: string;
  onInfo?: (info: Aria3DModelInfo) => void;
}

const LABEL: Record<string, string> = {
  rust: "in rust",
  bezig: "voert een taak uit",
  wacht: "wacht op jouw goedkeuring",
  luistert: "luistert",
  denkt: "denkt na",
  spreekt: "spreekt",
  voltooid: "is klaar",
  fout: "vraagt aandacht",
  gepauzeerd: "gepauzeerd",
  neutraal: "voorbeeld",
};

const RIM_COLOR: Record<string, string> = {
  rust: "#ff4466",
  luistert: "#22d3ee",
  denkt: "#818cf8",
  bezig: "#38bdf8",
  spreekt: "#fb7185",
  voltooid: "#34d399",
  wacht: "#fbbf24",
  fout: "#ef4444",
  gepauzeerd: "#64748b",
  neutraal: "#a78bfa",
};

/** Ruim alleen de eigen skeleton van een kloon op; gedeelde vormen/texturen worden pas vrijgegeven via releaseModel(). */
function disposeCloneSkeletons(root: THREE.Object3D) {
  const seen = new Set<THREE.Skeleton>();
  root.traverse((o) => {
    const skinned = o as THREE.SkinnedMesh;
    if (skinned.isSkinnedMesh && skinned.skeleton) seen.add(skinned.skeleton);
  });
  for (const s of seen) s.dispose();
}

function countTriangles(root: THREE.Object3D): number {
  let tris = 0;
  root.traverse((o) => {
    const mesh = o as THREE.Mesh;
    if (!mesh.isMesh || !mesh.geometry) return;
    const g = mesh.geometry;
    if (g.index) tris += Math.floor(g.index.count / 3);
    else if (g.attributes.position) tris += Math.floor(g.attributes.position.count / 3);
  });
  return tris;
}

function CameraAim({ framing, targetY, distance }: { framing: "portrait" | "full"; targetY: number; distance: number }) {
  const { camera } = useThree();
  const engine = useEngine();
  useEffect(() => {
    const camY = framing === "portrait" ? targetY + 0.015 : targetY + 0.04;
    camera.position.set(0, camY, distance);
    camera.lookAt(0, targetY, 0);
    camera.updateProjectionMatrix();
    engine.invalidate();
  }, [camera, framing, targetY, distance, engine]);
  return null;
}

function AriaScene({
  url,
  status,
  framing,
  dragYaw,
  live,
  onInfo,
  onFail,
}: {
  url: string;
  status: AvatarActivity;
  framing: "portrait" | "full";
  dragYaw: React.MutableRefObject<number>;
  live: React.MutableRefObject<{
    status: AvatarActivity;
    animated: boolean;
    audioLevel?: () => number | null;
    audioViseme?: () => Viseme | null;
  }>;
  onInfo?: (info: Aria3DModelInfo) => void;
  onFail: (reason: string) => void;
}) {
  const engine = useEngine();
  const pivot = useRef<THREE.Group>(null);
  const rimLight = useRef<THREE.PointLight>(null);
  const [loaded, setLoaded] = useState<{
    model: AnimatedModel;
    offset: [number, number, number];
    height: number;
    hasRig: boolean;
  } | null>(null);
  const animator = useMemo(() => createAnimator(seedFor("aria-3d")), []);
  const infoRef = useRef(onInfo);
  infoRef.current = onInfo;
  const failRef = useRef(onFail);
  failRef.current = onFail;

  useEffect(() => {
    let alive = true;
    let instance: AnimatedModel | null = null;
    let sceneRoot: THREE.Object3D | null = null;
    let acquired = false;

    void acquireModel(url)
      .then((res) => {
        acquired = true;
        if (!alive) {
          disposeCloneSkeletons(res.scene);
          void releaseModel(url);
          return;
        }
        sceneRoot = res.scene;
        res.scene.updateMatrixWorld(true);
        const box = new THREE.Box3().setFromObject(res.scene);
        const size = new THREE.Vector3();
        const center = new THREE.Vector3();
        box.getSize(size);
        box.getCenter(center);
        // Model netjes centreren op (0, 0, 0) met voeten onderaan.
        const height = Math.max(0.1, size.y);
        const offset: [number, number, number] = [-center.x, -box.min.y - height / 2, -center.z];

        const animated = createAnimatedModel(res.scene, res.animations);
        const initialClip = pickClipForStatus(live.current.status, animated.can.clips);
        if (initialClip) animated.play(initialClip, 0);
        instance = animated;
        const hasRig = animated.can.head || animated.can.neck || animated.can.face.length > 0 || animated.can.clips.length > 0;
        const triangles = countTriangles(res.scene);
        infoRef.current?.({ capabilities: animated.can, triangles });
        setLoaded({ model: animated, offset, height, hasRig });
        engine.invalidate();
      })
      .catch(() => {
        if (alive) failRef.current("Het 3D-model van ARIA kon niet geladen worden.");
      });

    return () => {
      alive = false;
      engine.setMoving("aria-3d", false);
      instance?.dispose();
      if (sceneRoot) disposeCloneSkeletons(sceneRoot);
      if (acquired) void releaseModel(url);
    };
  }, [url, engine]);

  // Wissel vloeiend tussen de echte skelet-animaties (rust_houding, luisteren, nadenken, praten) als ARIA's status verandert.
  useEffect(() => {
    if (!loaded) return;
    const clip = pickClipForStatus(status, loaded.model.can.clips);
    if (clip) {
      loaded.model.play(clip, 0.45);
      engine.invalidate();
    }
  }, [loaded, status, engine]);

  // Tekenlus alleen laten lopen als beweging aan staat.
  const moving = live.current.animated && engine.motion;
  useEffect(() => {
    engine.setMoving("aria-3d", !!loaded && moving);
    engine.invalidate();
  }, [loaded, moving, engine]);

  useFrame(({ clock }, dt) => {
    if (!loaded) return;
    const now = live.current;
    const isMoving = now.animated && engine.motion;
    const audio = now.audioLevel?.() ?? null;
    const viseme = now.audioViseme?.() ?? null;
    const pose = animator.step(now.status, clock.elapsedTime, audio, isMoving, viseme);

    if (loaded.hasRig) {
      loaded.model.update(dt);
      loaded.model.applyPose(pose);
    }

    const g = pivot.current;
    if (g) {
      const hasBodyClips = loaded.model.can.clips.length > 0;
      const targetYaw = dragYaw.current + (isMoving ? pose.headYaw * (hasBodyClips ? 0.12 : loaded.hasRig ? 0.25 : 0.72) : 0);
      const targetPitch = isMoving ? pose.headPitch * (hasBodyClips ? 0.08 : loaded.hasRig ? 0.2 : 0.45) : 0;
      const targetRoll = isMoving ? pose.headRoll * (hasBodyClips ? 0.06 : loaded.hasRig ? 0.2 : 0.35) : 0;
      const breathY = isMoving && !hasBodyClips ? Math.sin(clock.elapsedTime * 1.8) * 0.0045 : 0;
      const speakBoost = isMoving && !hasBodyClips && now.status === "spreekt" && audio ? audio * 0.006 : 0;

      g.rotation.y += (targetYaw - g.rotation.y) * Math.min(1, dt * 8 + 0.12);
      g.rotation.x += (targetPitch - g.rotation.x) * Math.min(1, dt * 8 + 0.12);
      g.rotation.z += (targetRoll - g.rotation.z) * Math.min(1, dt * 8 + 0.12);
      g.position.y = breathY + speakBoost;
    }

    const rim = rimLight.current;
    if (rim) {
      rim.color.set(RIM_COLOR[now.status] ?? RIM_COLOR.rust);
      const pulse = isMoving ? 0.5 + 0.5 * Math.sin(clock.elapsedTime * (now.status === "denkt" || now.status === "bezig" ? 4.2 : 2.1)) : 0.4;
      const voiceLift = now.status === "spreekt" && audio ? audio * 2.2 : 0;
      rim.intensity = 1.6 + pulse * 0.8 + voiceLift;
    }
  });

  const height = loaded?.height ?? 0.95;
  const targetY = framing === "portrait" ? height * 0.32 : 0.0;
  const distance = framing === "portrait" ? height * 0.54 : height * 1.72;

  return (
    <>
      <CameraAim framing={framing} targetY={targetY} distance={distance} />
      {/* Studio-driepuntsbelichting voor realistische huidtinten en diepte op het donkere pantser */}
      <hemisphereLight args={[0xeaf2ff, 0x1a1330, 1.35]} />
      <directionalLight position={[1.4, 2.0, 2.2]} intensity={2.2} color="#fff5ec" />
      <directionalLight position={[-1.6, 0.8, 1.2]} intensity={0.95} color="#b7d4ff" />
      <pointLight ref={rimLight} position={[0, height * 0.35, -0.7]} intensity={2.0} distance={4} color="#ff4466" />
      <group ref={pivot}>
        {loaded && <primitive object={loaded.model.root} position={loaded.offset} />}
      </group>
    </>
  );
}

export default function Aria3DModelView({
  status,
  animated = true,
  audioLevel,
  audioViseme,
  framing = "portrait",
  interactive = false,
  qualityChoice = "auto",
  meter = false,
  name = "ARIA",
  className,
  onInfo,
}: Aria3DModelViewProps) {
  const gpu = useMemo(() => detectGpu(), []);
  const quality = resolveQuality(qualityChoice, gpu);
  const [failed, setFailed] = useState<string | null>(gpu.webgl2 ? null : gpu.reason ?? "Geen WebGL2 beschikbaar");
  const dragYaw = useRef(0);
  const dragging = useRef<{ x: number; startYaw: number } | null>(null);
  const live = useRef({ status, animated, audioLevel, audioViseme });
  live.current = { status, animated, audioLevel, audioViseme };
  const url = `${import.meta.env.BASE_URL}${ARIA_3D_URL_PATH}`;
  const label = `${name} in 3D, ${LABEL[status] ?? "voorbeeld"}`;

  const onFail = useCallback((reason: string) => setFailed(reason), []);

  if (failed || !quality) {
    const reason = failed ?? "Geen WebGL2 beschikbaar";
    return (
      <div className={`aria-3d-stage aria-3d-fallback${className ? ` ${className}` : ""}`} role="img" aria-label={label} title={reason}>
        <img className="aria-2d5-still" src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt={label} draggable={false} />
        <span className="aria-3d-fallback-note">{reason}</span>
      </div>
    );
  }

  return (
    <div
      className={`aria-3d-stage${framing === "full" ? " is-full" : ""}${interactive ? " is-interactive" : ""}${className ? ` ${className}` : ""}`}
      data-status={status}
      data-framing={framing}
      onPointerDown={
        interactive
          ? (e) => {
              dragging.current = { x: e.clientX, startYaw: dragYaw.current };
              (e.currentTarget as HTMLDivElement).setPointerCapture?.(e.pointerId);
            }
          : undefined
      }
      onPointerMove={
        interactive
          ? (e) => {
              if (!dragging.current) return;
              dragYaw.current = dragging.current.startYaw + (e.clientX - dragging.current.x) * 0.012;
            }
          : undefined
      }
      onPointerUp={
        interactive
          ? () => {
              dragging.current = null;
            }
          : undefined
      }
      onDoubleClick={
        interactive
          ? () => {
              dragYaw.current = 0;
            }
          : undefined
      }
      title={interactive ? "Sleep om ARIA 360° te draaien · dubbelklik om te resetten" : undefined}
    >
      <Suspense fallback={null}>
        <Visual3DCanvas
          quality={quality}
          adaptive={qualityChoice === "auto"}
          motion={animated}
          camera={{ position: [0, framing === "portrait" ? 0.32 : 0.04, framing === "portrait" ? 0.54 : 1.65], fov: framing === "portrait" ? 30 : 34 }}
          label={label}
          onFail={onFail}
          meter={meter}
        >
          <AriaScene url={url} status={status} framing={framing} dragYaw={dragYaw} live={live} onInfo={onInfo} onFail={onFail} />
        </Visual3DCanvas>
      </Suspense>
    </div>
  );
}
