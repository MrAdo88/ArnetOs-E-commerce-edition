// ARNET Visual Engine 3D (B229) — een geladen 3D-personage laten leven.
// Skeletanimatie via de AnimationMixer van Three.js (vloeiend in elkaar overlopen), plus het gezicht en
// het hoofd uit de BESTAANDE animator (avatarAnimator.ts): dezelfde houding die ARIA 2.5D gebruikt, dus
// dezelfde echte toestanden (luistert, denkt, spreekt, klaar, fout…). Geen tweede animator.
//
// Wat een model kan, hangt af van het model: gezichtsvormen (morph targets) volgens de gangbare namen
// (ARKit, Ready Player Me, VRM) en botten met "head"/"neck" in de naam. Wat ontbreekt, wordt gemeld,
// niet nagebootst.

import * as THREE from "three";
import type { AvatarPose } from "../avatarAnimator";

/** Gangbare namen per gezichtsonderdeel, in volgorde van voorkeur. */
export const MORPH_NAMES = {
  blinkL: ["eyeBlinkLeft", "eyeBlink_L", "Blink_L", "blink_l", "blinkLeft"],
  blinkR: ["eyeBlinkRight", "eyeBlink_R", "Blink_R", "blink_r", "blinkRight"],
  blink: ["blink", "Blink", "eyesClosed"],
  jaw: ["jawOpen", "mouthOpen", "viseme_aa", "aa", "A"],
  smileL: ["mouthSmileLeft", "mouthSmile_L"],
  smileR: ["mouthSmileRight", "mouthSmile_R"],
  smile: ["mouthSmile", "smile", "happy"],
  frownL: ["mouthFrownLeft", "mouthFrown_L"],
  frownR: ["mouthFrownRight", "mouthFrown_R"],
  browUp: ["browInnerUp", "browUp"],
  browDownL: ["browDownLeft", "browDown_L"],
  browDownR: ["browDownRight", "browDown_R"],
  wide: ["mouthStretchLeft", "mouthWide"],
  round: ["mouthFunnel", "viseme_O", "oh", "O"],
} as const;
export type FaceChannel = keyof typeof MORPH_NAMES;

interface MorphSlot {
  mesh: THREE.Mesh;
  index: number;
}

export interface ModelCapabilities {
  clips: string[];
  face: FaceChannel[];
  head: boolean;
  neck: boolean;
}

export interface AnimatedModel {
  root: THREE.Object3D;
  can: ModelCapabilities;
  /** Speel een animatie (bijv. "idle"); loopt vloeiend over vanaf wat er nu speelt. Onbekend = niets. */
  play: (clip: string, fadeSeconds?: number) => boolean;
  /** Gezicht en hoofd naar deze houding (uit de bestaande animator). */
  applyPose: (pose: AvatarPose) => void;
  /** Tijd vooruit (seconden, begrensd zoals overal in ARNET). */
  update: (dt: number) => void;
  dispose: () => void;
}

function findMorphs(root: THREE.Object3D): Partial<Record<FaceChannel, MorphSlot[]>> {
  const out: Partial<Record<FaceChannel, MorphSlot[]>> = {};
  root.traverse((o) => {
    const mesh = o as THREE.Mesh;
    const dict = mesh.morphTargetDictionary;
    if (!dict || !mesh.morphTargetInfluences) return;
    for (const channel of Object.keys(MORPH_NAMES) as FaceChannel[]) {
      const name = MORPH_NAMES[channel].find((n) => n in dict);
      if (name !== undefined) (out[channel] ??= []).push({ mesh, index: dict[name] });
    }
  });
  return out;
}

function findBone(root: THREE.Object3D, pattern: RegExp): THREE.Object3D | null {
  let found: THREE.Object3D | null = null;
  root.traverse((o) => {
    if (!found && (o as THREE.Bone).isBone && pattern.test(o.name)) found = o;
  });
  return found;
}

export function createAnimatedModel(root: THREE.Object3D, clips: THREE.AnimationClip[]): AnimatedModel {
  const mixer = new THREE.AnimationMixer(root);
  const actions = new Map(clips.map((c) => [c.name, mixer.clipAction(c)]));
  let current: THREE.AnimationAction | null = null;
  const morphs = findMorphs(root);
  const head = findBone(root, /(^|[^a-z])head($|[^a-z])|head$/i);
  const neck = findBone(root, /neck/i);
  const headRest = head ? (head as THREE.Object3D).quaternion.clone() : null;
  const neckRest = neck ? (neck as THREE.Object3D).quaternion.clone() : null;
  const euler = new THREE.Euler(), extra = new THREE.Quaternion();

  const set = (channel: FaceChannel, value: number) => {
    for (const slot of morphs[channel] ?? []) slot.mesh.morphTargetInfluences![slot.index] = Math.max(0, Math.min(1, value));
  };

  return {
    root,
    can: { clips: [...actions.keys()], face: Object.keys(morphs) as FaceChannel[], head: head !== null, neck: neck !== null },
    play(name, fade = 0.35) {
      const next = actions.get(name);
      if (!next) return false;
      if (next === current) return true;
      next.reset().setEffectiveWeight(1).play();
      if (current) current.crossFadeTo(next, fade, false);
      current = next;
      return true;
    },
    applyPose(p) {
      // Knipperen: per oog als het model dat kan, anders beide samen.
      if (morphs.blinkL || morphs.blinkR) {
        set("blinkL", p.blink);
        set("blinkR", p.blink);
      } else set("blink", p.blink);
      // Mond alleen op echt geluid (mouthOpen komt uit de bestaande animator en is 0 zonder geluid).
      set("jaw", p.mouthOpen);
      set("round", Math.max(0, 1 - p.mouthWide) * 2 * p.mouthOpen);
      set("wide", Math.max(0, p.mouthWide - 1) * 2 * p.mouthOpen);
      const smile = Math.max(0, p.smile), frown = Math.max(0, -p.smile);
      if (morphs.smileL || morphs.smileR) {
        set("smileL", smile);
        set("smileR", smile);
      } else set("smile", smile);
      set("frownL", frown);
      set("frownR", frown);
      set("browUp", Math.max(0, (p.browL + p.browR) / 2) + Math.max(0, -p.browTilt) * 0.6);
      set("browDownL", Math.max(0, -p.browL) + Math.max(0, p.browTilt) * 0.5);
      set("browDownR", Math.max(0, -p.browR) + Math.max(0, p.browTilt) * 0.5);
      // Hoofd (70%) en hals (30%) draaien bovenop wat de skeletanimatie doet.
      if (head && headRest) {
        euler.set(-p.headPitch * 0.7, p.headYaw * 0.7, p.headRoll * 0.7);
        head.quaternion.copy(headRest).multiply(extra.setFromEuler(euler));
      }
      if (neck && neckRest) {
        euler.set(-p.headPitch * 0.3, p.headYaw * 0.3, p.headRoll * 0.3);
        neck.quaternion.copy(neckRest).multiply(extra.setFromEuler(euler));
      }
    },
    update(dt) {
      mixer.update(Math.max(0, Math.min(0.1, Number.isFinite(dt) ? dt : 0)));
    },
    dispose() {
      mixer.stopAllAction();
      mixer.uncacheRoot(root);
    },
  };
}
