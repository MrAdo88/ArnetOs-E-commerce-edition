// ARNET Brain 3D Neural Web (B229). Hetzelfde web als op het dashboard, maar met echte ruimtelijke diepte:
// draaien, van boven en onder bekijken, zoomen en onderdelen aanklikken. Elke kleur en elk lichtsignaal
// komt uit dezelfde echte gegevens als het 2D-web (lib/neural.ts); er beweegt niets zonder echte reden.
//
// Wordt pas geladen als iemand de 3D-weergave kiest (Three.js zit dus niet in de opstart van de app).
import { useFrame, useThree, type ThreeEvent } from "@react-three/fiber";
import { useEffect, useMemo, useRef, useState } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { coreIntensity, NODE_ORDER, STATE_ENERGY, STATE_RGB, STATE_WORD, type NeuralEvent, type NodeId, type NodeView } from "../../lib/neural";
import { nodePositions, pointOf, pulseAt, pulsesFor, rgbToHex, webEdges, type Pulse3D } from "../../lib/visual3d/neural3d";
import type { VisualQuality } from "../../lib/visual3d/quality";
import { useEngine, Visual3DCanvas } from "./Visual3DCanvas";

export interface NeuralWeb3DProps {
  nodes: NodeView[];
  subscribe: (fn: (events: NeuralEvent[]) => void) => () => void;
  selected: NodeId | "brain" | null;
  onSelect: (id: NodeId | "brain" | null) => void;
  quality: VisualQuality;
  adaptive: boolean;
  motion: boolean;
  focusRef: React.MutableRefObject<(() => void) | null>;
  resetRef: React.MutableRefObject<(() => void) | null>;
  zoomRef: React.MutableRefObject<((f: number) => void) | null>;
  summary: string;
  onFail: (reason: string) => void;
}

const POS = nodePositions();
const EDGES = webEdges();
const HOME = new THREE.Vector3(0, 3, 12);
const MAX_PULSES = 40;

function color(rgb: string) {
  return new THREE.Color(rgbToHex(rgb));
}

/** Draaien, kantelen en zoomen met muis, touchpad of vinger. Na loslaten nog even uitlopen. */
function CameraRig({ focusRef, resetRef, zoomRef, nodes }: Pick<NeuralWeb3DProps, "focusRef" | "resetRef" | "zoomRef" | "nodes">) {
  const { camera, gl } = useThree();
  const engine = useEngine();
  const controls = useMemo(() => new OrbitControls(camera, gl.domElement), [camera, gl]);
  const live = useRef(nodes);
  live.current = nodes;
  useEffect(() => {
    controls.enableDamping = engine.motion;
    controls.dampingFactor = 0.08;
    controls.enablePan = false;
    controls.minDistance = 5;
    controls.maxDistance = 17;
    // Van boven én van onder bekijken, net niet recht van boven (anders kantelt het beeld om).
    controls.minPolarAngle = 0.12;
    controls.maxPolarAngle = Math.PI - 0.12;
    controls.rotateSpeed = 0.7;
    let settle = 0;
    const change = () => engine.invalidate();
    const start = () => {
      window.clearTimeout(settle);
      engine.setMoving("camera", true);
    };
    const end = () => {
      settle = window.setTimeout(() => engine.setMoving("camera", false), 900);
    };
    controls.addEventListener("change", change);
    controls.addEventListener("start", start);
    controls.addEventListener("end", end);
    return () => {
      window.clearTimeout(settle);
      controls.removeEventListener("change", change);
      controls.removeEventListener("start", start);
      controls.removeEventListener("end", end);
      controls.dispose();
      engine.setMoving("camera", false);
    };
  }, [controls, engine]);
  useEffect(() => {
    const fly = (to: THREE.Vector3) => {
      camera.position.copy(to);
      controls.target.set(0, 0, 0);
      controls.update();
      engine.invalidate();
    };
    resetRef.current = () => fly(HOME);
    zoomRef.current = (f) => {
      const d = THREE.MathUtils.clamp(camera.position.length() / f, controls.minDistance, controls.maxDistance);
      fly(camera.position.clone().setLength(d));
    };
    focusRef.current = () => {
      const busiest = [...live.current].filter((n) => n.id !== "aria").sort((a, b) => STATE_ENERGY[b.state] - STATE_ENERGY[a.state])[0];
      if (!busiest || STATE_ENERGY[busiest.state] < 0.3) return fly(HOME);
      const p = new THREE.Vector3(...POS[busiest.id]);
      fly(p.clone().setLength(9).add(new THREE.Vector3(0, 1.2, 0)));
    };
    return () => {
      resetRef.current = null;
      zoomRef.current = null;
      focusRef.current = null;
    };
  }, [camera, controls, engine, focusRef, resetRef, zoomRef]);
  useFrame(() => {
    controls.update();
  });
  return null;
}

/** De draden van het web; lichter waar beide kanten echt actief zijn. */
function Threads({ nodes }: { nodes: NodeView[] }) {
  const engine = useEngine();
  const geometry = useMemo(() => {
    const g = new THREE.BufferGeometry();
    const p: number[] = [];
    for (const [a, b] of EDGES) p.push(...pointOf(a, POS), ...pointOf(b, POS));
    g.setAttribute("position", new THREE.Float32BufferAttribute(p, 3));
    g.setAttribute("color", new THREE.Float32BufferAttribute(new Float32Array(p.length), 3));
    return g;
  }, []);
  useEffect(() => () => geometry.dispose(), [geometry]);
  useEffect(() => {
    const state = new Map(nodes.map((n) => [n.id, n.state]));
    const col = geometry.getAttribute("color") as THREE.BufferAttribute;
    const base = new THREE.Color(0x3b5bdb), c = new THREE.Color();
    EDGES.forEach(([a, b], i) => {
      for (const [k, end] of [[0, a], [1, b]] as const) {
        const s = end === "core" ? null : state.get(end);
        const energy = s ? STATE_ENERGY[s] : 0.3;
        c.copy(base).lerp(s ? color(STATE_RGB[s]) : base, Math.min(1, energy)).multiplyScalar(0.35 + 0.65 * energy);
        col.setXYZ(i * 2 + k, c.r, c.g, c.b);
      }
    });
    col.needsUpdate = true;
    engine.invalidate();
  }, [nodes, geometry, engine]);
  return (
    <lineSegments geometry={geometry}>
      <lineBasicMaterial vertexColors transparent opacity={0.55} depthWrite={false} />
    </lineSegments>
  );
}

/** Een naambordje dat altijd naar je toe kijkt (zonder externe lettertypes of bibliotheken). */
function useLabel(title: string, line: string, rgb: string) {
  const texture = useMemo(() => {
    const c = document.createElement("canvas");
    c.width = 512;
    c.height = 144;
    const g = c.getContext("2d");
    if (g) {
      g.fillStyle = "rgba(8, 14, 34, 0.82)";
      g.strokeStyle = `rgba(${rgb}, 0.9)`;
      g.lineWidth = 4;
      g.beginPath();
      g.roundRect(8, 8, 496, 128, 34);
      g.fill();
      g.stroke();
      g.fillStyle = `rgb(${rgb})`;
      g.beginPath();
      g.arc(54, 72, 14, 0, Math.PI * 2);
      g.fill();
      g.fillStyle = "#eef3ff";
      g.font = "600 46px Inter, system-ui, sans-serif";
      g.fillText(title, 86, 66, 400);
      g.fillStyle = "rgba(205, 218, 255, 0.85)";
      g.font = "400 32px Inter, system-ui, sans-serif";
      g.fillText(line, 86, 110, 400);
    }
    const t = new THREE.CanvasTexture(c);
    t.colorSpace = THREE.SRGBColorSpace;
    t.anisotropy = 4;
    return t;
  }, [title, line, rgb]);
  useEffect(() => () => texture.dispose(), [texture]);
  return texture;
}

function Node({ node, selected, flash, onSelect, detail }: { node: NodeView; selected: boolean; flash: React.MutableRefObject<Map<NodeId, { until: number; rgb: string }>>; onSelect: NeuralWeb3DProps["onSelect"]; detail: number }) {
  const engine = useEngine();
  const mesh = useRef<THREE.Mesh>(null);
  const material = useRef<THREE.MeshStandardMaterial>(null);
  const energy = STATE_ENERGY[node.state];
  const rgb = STATE_RGB[node.state];
  const label = useLabel(node.title, node.label || STATE_WORD[node.state], rgb);
  const p = POS[node.id];
  const alive = engine.motion && energy >= 0.7;
  const radius = node.id === "aria" ? 0.42 : 0.3;
  const segments = Math.round(12 + 20 * detail);
  useEffect(() => {
    engine.setMoving(`node:${node.id}`, alive);
    engine.invalidate();
    return () => engine.setMoving(`node:${node.id}`, false);
  }, [alive, engine, node.id, node.state]);
  useFrame(({ clock }) => {
    const m = mesh.current, mat = material.current;
    if (!m || !mat) return;
    const t = clock.elapsedTime;
    // Ademen alleen bij echt werk; anders staat de node stil.
    const breath = alive ? 1 + 0.06 * Math.sin(t * 2.4 + node.id.length) : 1;
    m.scale.setScalar(breath * (selected ? 1.18 : 1));
    const f = flash.current.get(node.id);
    const now = performance.now();
    if (f && f.until > now) {
      mat.emissive.set(rgbToHex(f.rgb));
      mat.emissiveIntensity = 0.6 + 1.6 * ((f.until - now) / 900);
    } else {
      if (f) flash.current.delete(node.id);
      mat.emissive.set(rgbToHex(rgb));
      mat.emissiveIntensity = 0.12 + 0.95 * energy;
    }
  });
  const click = (e: ThreeEvent<MouseEvent>) => {
    e.stopPropagation();
    onSelect(selected ? null : node.id);
  };
  return (
    <group position={p as unknown as THREE.Vector3Tuple}>
      <mesh
        ref={mesh}
        onClick={click}
        onPointerOver={(e) => {
          e.stopPropagation();
          document.body.style.cursor = "pointer";
        }}
        onPointerOut={() => (document.body.style.cursor = "")}
      >
        <sphereGeometry args={[radius, segments, Math.round(segments * 0.7)]} />
        <meshStandardMaterial ref={material} color={rgbToHex(rgb)} roughness={0.35} metalness={0.15} emissive={rgbToHex(rgb)} emissiveIntensity={0.12 + 0.95 * energy} />
      </mesh>
      {selected && (
        <mesh scale={1.55}>
          <sphereGeometry args={[radius, 24, 16]} />
          <meshBasicMaterial color={0xffffff} transparent opacity={0.12} side={THREE.BackSide} depthWrite={false} />
        </mesh>
      )}
      {/* Het bordje hangt op het scherm altijd boven de bol, uit welke richting je ook kijkt. */}
      <sprite scale={[1.25, 0.35, 1]} center={new THREE.Vector2(0.5, -0.55 - radius * 2.2)} renderOrder={2}>
        <spriteMaterial map={label} transparent depthWrite={false} opacity={selected || energy >= 0.45 ? 1 : 0.82} />
      </sprite>
    </group>
  );
}

/** De kern (ARNET Brain): straalt sterker naarmate er meer echt gebeurt; draait alleen als er werk is. */
function Core({ nodes, selected, onSelect, detail }: { nodes: NodeView[]; selected: boolean; onSelect: NeuralWeb3DProps["onSelect"]; detail: number }) {
  const engine = useEngine();
  const shell = useRef<THREE.Mesh>(null);
  const intensity = coreIntensity(nodes);
  // Draaien alleen als er echt gewerkt wordt (zelfde regel als bij de nodes); in rust staat alles stil.
  const alive = engine.motion && nodes.some((n) => STATE_ENERGY[n.state] >= 0.7);
  useEffect(() => {
    engine.setMoving("core", alive);
    engine.invalidate();
    return () => engine.setMoving("core", false);
  }, [alive, engine, intensity]);
  useFrame((_, dt) => {
    if (alive && shell.current) shell.current.rotation.y += dt * 0.25 * intensity;
  });
  return (
    <group onClick={(e) => (e.stopPropagation(), onSelect(selected ? null : "brain"))}>
      <mesh scale={selected ? 1.12 : 1}>
        <sphereGeometry args={[0.55, Math.round(16 + 24 * detail), Math.round(12 + 16 * detail)]} />
        <meshStandardMaterial color={0x6d5cff} emissive={0x6d5cff} emissiveIntensity={0.35 + 0.9 * intensity} roughness={0.25} metalness={0.3} />
      </mesh>
      <mesh ref={shell}>
        <icosahedronGeometry args={[0.95, 1]} />
        <meshBasicMaterial color={0x9aa8ff} wireframe transparent opacity={0.25 + 0.35 * intensity} depthWrite={false} />
      </mesh>
    </group>
  );
}

/** Lichtsignalen: één per echte gebeurtenis, langs de draden van bron naar doel. */
function Pulses({ subscribe, flash }: { subscribe: NeuralWeb3DProps["subscribe"]; flash: React.MutableRefObject<Map<NodeId, { until: number; rgb: string }>> }) {
  const engine = useEngine();
  const mesh = useRef<THREE.InstancedMesh>(null);
  const live = useRef<Pulse3D[]>([]);
  const m4 = useMemo(() => new THREE.Matrix4(), []);
  const hidden = useMemo(() => new THREE.Matrix4().makeScale(0, 0, 0), []);
  useEffect(
    () =>
      subscribe((events) => {
        if (!engine.motion) {
          // Minder beweging: geen bewegend licht, wel even oplichten waar het gebeurt.
          for (const e of events) flash.current.set(e.targetId ?? e.sourceId, { until: performance.now() + 900, rgb: STATE_RGB[e.state === "error" ? "fout" : e.state === "completed" ? "klaar" : "bezig"] });
          engine.setMoving("pulses", true);
          return;
        }
        live.current = [...live.current, ...pulsesFor(events, performance.now() / 1000)].slice(-MAX_PULSES);
        engine.setMoving("pulses", true);
      }),
    [subscribe, engine, flash],
  );
  useFrame(() => {
    const m = mesh.current;
    if (!m) return;
    const now = performance.now() / 1000;
    const keep: Pulse3D[] = [];
    let i = 0;
    for (const p of live.current) {
      const at = pulseAt(p, now, POS);
      if (at) {
        keep.push(p);
        m4.makeTranslation(at[0], at[1], at[2]);
        m.setMatrixAt(i, m4);
        m.setColorAt(i, color(p.rgb));
        i++;
      } else if (now >= p.start + p.duration && p.flash) {
        const end = p.route[p.route.length - 1];
        if (end !== "core") flash.current.set(end, { until: performance.now() + 900, rgb: STATE_RGB[p.flash] });
      }
    }
    for (let j = i; j < MAX_PULSES; j++) m.setMatrixAt(j, hidden);
    m.count = MAX_PULSES;
    m.instanceMatrix.needsUpdate = true;
    if (m.instanceColor) m.instanceColor.needsUpdate = true;
    live.current = keep;
    // Ook het nagloeien van een voltooide of mislukte taak telt als beweging.
    if (!keep.length) engine.setMoving("pulses", flash.current.size > 0);
  });
  return (
    // Gloeiend licht dat ook door een bol heen zichtbaar blijft: een signaal mag niet achter een node verdwijnen.
    <instancedMesh ref={mesh} args={[undefined, undefined, MAX_PULSES]} frustumCulled={false} renderOrder={3}>
      <sphereGeometry args={[0.17, 16, 12]} />
      <meshBasicMaterial toneMapped={false} transparent opacity={0.95} depthTest={false} depthWrite={false} blending={THREE.AdditiveBlending} />
    </instancedMesh>
  );
}

function Scene(props: NeuralWeb3DProps) {
  const engine = useEngine();
  const flash = useRef(new Map<NodeId, { until: number; rgb: string }>());
  const byId = new Map(props.nodes.map((n) => [n.id, n]));
  return (
    <>
      <fog attach="fog" args={[0x0a1230, 9, 24]} />
      <ambientLight intensity={0.45} />
      <hemisphereLight args={[0xbfd4ff, 0x14143a, 0.6]} />
      <directionalLight position={[4, 8, 6]} intensity={1.1} castShadow={engine.profile.shadows} />
      <CameraRig focusRef={props.focusRef} resetRef={props.resetRef} zoomRef={props.zoomRef} nodes={props.nodes} />
      <Threads nodes={props.nodes} />
      <Core nodes={props.nodes} selected={props.selected === "brain"} onSelect={props.onSelect} detail={engine.profile.detail} />
      {NODE_ORDER.map((id) => {
        const n = byId.get(id);
        return n ? <Node key={id} node={n} selected={props.selected === id} flash={flash} onSelect={props.onSelect} detail={engine.profile.detail} /> : null;
      })}
      <Pulses subscribe={props.subscribe} flash={flash} />
    </>
  );
}

export default function NeuralWeb3D(props: NeuralWeb3DProps) {
  const [why, setWhy] = useState<string | null>(null);
  const fail = props.onFail;
  return (
    <div className="nw-3d" data-testid="neural-web-3d">
      {/* Voor toetsenbord en schermlezer: dezelfde onderdelen als knoppen. */}
      <ul className="sr-only" aria-label="Onderdelen van ARNET Brain">
        <li>
          <button type="button" onClick={() => props.onSelect("brain")}>ARNET Brain: {props.summary}</button>
        </li>
        {props.nodes.map((n) => (
          <li key={n.id}>
            <button type="button" aria-pressed={props.selected === n.id} onClick={() => props.onSelect(n.id)}>
              {n.title}: {n.label || STATE_WORD[n.state]}
            </button>
          </li>
        ))}
      </ul>
      {why ? (
        <p className="nw-3d-note">{why}</p>
      ) : (
        <Visual3DCanvas
          quality={props.quality}
          adaptive={props.adaptive}
          motion={props.motion}
          camera={{ position: HOME.toArray() as [number, number, number], fov: 42 }}
          label={`ARNET Brain in 3D: ${props.summary}. Slepen om te draaien, scrollen om te zoomen.`}
          onFail={(reason) => {
            setWhy(reason);
            fail(reason);
          }}
        >
          <Scene {...props} />
        </Visual3DCanvas>
      )}
    </div>
  );
}
