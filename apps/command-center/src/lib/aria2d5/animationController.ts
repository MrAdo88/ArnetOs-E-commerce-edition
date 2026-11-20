// ARIA 2.5D — de regisseur van de animatie (B228).
// Het gezicht, het hoofd, de ademhaling en de mond komen uit de BESTAANDE animator (avatarAnimator.ts):
// er is geen tweede animator en geen tweede stemkoppeling. Deze regisseur voegt toe wat alleen het
// 2.5D-personage heeft: armen en handen (gebaren), nazwaaiend haar en de uitdrukkingslaag.
//
// Eén echte toestand tegelijk (rust, luistert, denkt, spreekt, bezig, klaar, wacht, fout) bepaalt één
// gebaar; tegenstrijdige animaties kunnen daardoor niet samen lopen. Elke overgang loopt via veren en
// vloeiend bijschuiven vanaf de houding van dat moment: een onderbreking geeft dus nooit een sprong.

import { createAnimator, REST_POSE, type AvatarActivity, type AvatarPose } from "../avatarAnimator";
import type { Viseme } from "../viseme";
import { approach, clamp, safeDt, smoothstep, springStep, type Spring } from "./animationBlending";
import { applyExpression, EXPRESSIONS, type AriaExpression } from "./facialExpressions";

export type AriaGesture = "geen" | "zwaai" | "uitleg" | "wijs" | "aandacht";

/** Eén hand: plaats van de pols in het tafereel (400×300), draaiing, en de vingers. */
export interface ArmPose {
  x: number;
  y: number;
  rot: number;
  /** 0 = ontspannen gesloten … 1 = open hand met gespreide vingers. */
  open: number;
  /** 0 … 1 = wijsvinger gestrekt, de rest gebogen. */
  point: number;
}

export interface RigPose {
  face: AvatarPose;
  /** Arm links in beeld en arm rechts in beeld. */
  left: ArmPose;
  right: ArmPose;
  /** Hoeveel het haar achterblijft bij het hoofd (in beeldpunten van het tafereel); 0 in rust. */
  hairLag: number;
  bangLag: number;
  /** Oplichtende regel op het hologram terwijl ARIA echt een taak uitvoert (0–1). */
  highlight: number;
  /** Zeer lichte beweging van de plantenbladeren (radialen). */
  leaf: number;
  gesture: AriaGesture;
}

export const REST_LEFT: Readonly<ArmPose> = Object.freeze({ x: 104, y: 338, rot: 0.05, open: 0.35, point: 0 });
export const REST_RIGHT: Readonly<ArmPose> = Object.freeze({ x: 308, y: 338, rot: -0.05, open: 0.35, point: 0 });

export const REST_RIG: Readonly<RigPose> = Object.freeze({
  face: REST_POSE as AvatarPose, left: REST_LEFT as ArmPose, right: REST_RIGHT as ArmPose, hairLag: 0, bangLag: 0, highlight: 0, leaf: 0, gesture: "geen",
});

export interface ControllerInput {
  /** De echte toestand van ARIA. */
  activity: AvatarActivity;
  /** Echte geluidssterkte van de voorgelezen stem (0–1) of null. */
  audio: number | null;
  viseme: Viseme | null;
  /** false = stilstaand beeld (avataranimaties uit of "minder beweging"). */
  moving: boolean;
  /** Alleen voor het voorbeeld bij Instellingen: een gebaar of uitdrukking laten zien. */
  gesture?: AriaGesture | null;
  expression?: AriaExpression | null;
}

export interface AriaController {
  step: (input: ControllerInput, nowSeconds: number) => RigPose;
  /** Eenmalig zwaaien (begroeting). */
  greet: () => void;
  reset: () => void;
}

const WAVE_SECONDS = 2.6;

/** Welk gebaar hoort bij de echte toestand? `talk` = hoe lang en luid er net echt gesproken is (0–1). */
export function gestureFor(activity: AvatarActivity, waving: boolean, talk: number, phrase: number): AriaGesture {
  if (activity === "gepauzeerd" || activity === "neutraal") return "geen";
  // Een fout gaat voor: geen vrolijk gezwaai of uitleggebaar tijdens een probleem.
  if (activity === "fout") return "geen";
  if (waving && (activity === "rust" || activity === "luistert" || activity === "voltooid")) return "zwaai";
  if (activity === "bezig") return "wijs";
  if (activity === "wacht") return "aandacht";
  // Uitleggebaar alleen terwijl er echt geluid is, en in zinsdelen: niet de hele tijd een hand in beeld.
  if (activity === "spreekt" && talk > 0.12 && phrase > 0) return "uitleg";
  return "geen";
}

/** Waar de handen heen gaan bij een gebaar op tijdstip `t`; `level` = echte geluidssterkte. */
export function gestureTargets(gesture: AriaGesture, t: number, level: number): { left: ArmPose; right: ArmPose } {
  const left = { ...REST_LEFT }, right = { ...REST_RIGHT };
  switch (gesture) {
    case "zwaai": {
      const w = Math.sin(t * 8.5);
      Object.assign(right, { x: 342 + 7 * w, y: 190 - 2 * Math.abs(w), rot: 0.1 + 0.32 * w, open: 1, point: 0 });
      break;
    }
    case "uitleg":
      Object.assign(right, { x: 346 + 3 * Math.sin(t * 1.7), y: 232 - 9 * level + 2 * Math.sin(t * 2.3), rot: 0.95 + 0.08 * Math.sin(t * 1.9), open: 1, point: 0 });
      break;
    case "wijs":
      Object.assign(left, { x: 88 - 2.5 * Math.max(0, Math.sin(t * 2.2)) ** 4, y: 208 - 2.5 * Math.max(0, Math.sin(t * 2.2)) ** 4, rot: -0.55, open: 0, point: 1 });
      break;
    case "aandacht":
      Object.assign(right, { x: 334, y: 240 - 3 * Math.max(0, Math.sin(t * 1.6)) ** 6, rot: 0.3 + 0.1 * Math.sin(t * 1.6), open: 0.85, point: 0 });
      break;
  }
  return { left, right };
}

interface ArmState {
  x: Spring;
  y: Spring;
  rot: number;
  open: number;
  point: number;
}

function armState(rest: ArmPose): ArmState {
  return { x: { x: rest.x, v: 0 }, y: { x: rest.y, v: 0 }, rot: rest.rot, open: rest.open, point: rest.point };
}

function moveArm(s: ArmState, target: ArmPose, dt: number): ArmPose {
  // Licht ondergedempt: de hand komt aan met een kleine, natuurlijke nazwaai.
  springStep(s.x, target.x, 70, 0.82, dt);
  springStep(s.y, target.y, 70, 0.82, dt);
  s.rot = approach(s.rot, target.rot, 12, dt);
  s.open = approach(s.open, target.open, 9, dt);
  s.point = approach(s.point, target.point, 9, dt);
  return { x: s.x.x, y: s.y.x, rot: s.rot, open: clamp(s.open, 0, 1), point: clamp(s.point, 0, 1) };
}

export function createAriaController(seed: number): AriaController {
  const animator = createAnimator(seed);
  let last: number | null = null;
  let left = armState(REST_LEFT), right = armState(REST_RIGHT);
  const hair: Spring = { x: 0, v: 0 }, bang: Spring = { x: 0, v: 0 };
  let waveUntil = -1, wantWave = false;
  let talk = 0, highlight = 0;
  let expressionWeight = 0;
  let overlay: Partial<AvatarPose> = {};
  let previous: AvatarActivity | null = null;

  function still(): RigPose {
    left = armState(REST_LEFT);
    right = armState(REST_RIGHT);
    hair.x = hair.v = bang.x = bang.v = 0;
    talk = highlight = expressionWeight = 0;
    waveUntil = -1;
    return { ...REST_RIG, face: { ...REST_POSE }, left: { ...REST_LEFT }, right: { ...REST_RIGHT } };
  }

  return {
    greet() {
      wantWave = true;
    },
    reset() {
      animator.reset();
      last = null;
      previous = null;
      still();
    },
    step(input, nowSeconds) {
      const t = Number.isFinite(nowSeconds) ? nowSeconds : 0;
      const activity = input.activity;
      if (!input.moving || activity === "gepauzeerd" || activity === "neutraal") {
        animator.step(activity, t, null, false, null);
        last = t;
        previous = activity;
        return still();
      }
      const dt = safeDt(last, t);
      last = t;
      const level = input.audio === null || !Number.isFinite(input.audio) ? 0 : clamp(input.audio, 0, 1);
      let face = animator.step(activity, t, input.audio, true, input.viseme);

      if (wantWave) {
        wantWave = false;
        waveUntil = t + WAVE_SECONDS;
      }
      // Een nieuwe toestand breekt de begroeting af (bijv. ARIA begint te luisteren of meldt een fout).
      if (previous !== null && previous !== activity && activity !== "rust") waveUntil = -1;
      previous = activity;
      const waving = t < waveUntil;

      // Hoeveel er net echt gesproken is: snel omhoog, rustig omlaag (een adempauze laat de hand niet vallen).
      talk = approach(talk, activity === "spreekt" ? smoothstep(0.02, 0.25, level) : 0, activity === "spreekt" && level > talk ? 6 : 1.4, dt);
      // Zinsdelen: ongeveer vier seconden gebaar, dan weer even rust.
      const phrase = Math.sin(t * 0.75 + 0.6) + 0.35;
      const gesture = input.gesture ?? gestureFor(activity, waving, talk, phrase);

      const targets = gestureTargets(gesture, t, level);
      const leftPose = moveArm(left, targets.left, dt);
      const rightPose = moveArm(right, targets.right, dt);

      // Uitdrukkingslaag: het voorbeeld mag er een kiezen; bij het begroeten hoort een glimlach.
      const expression: AriaExpression | null = input.expression ?? (gesture === "zwaai" ? "blij" : null);
      if (expression && expression !== "neutraal") overlay = EXPRESSIONS[expression];
      expressionWeight = approach(expressionWeight, expression && expression !== "neutraal" ? 1 : 0, 6, dt);
      face = applyExpression(face, overlay, expressionWeight);
      // Wijzen: het hoofd en de blik gaan mee naar het hologram (links in beeld).
      // De sterkte volgt de wijsvinger zelf, zodat hoofd en hand samen en zonder sprong terugkeren.
      const k = leftPose.point;
      if (k > 0.001) {
        face = { ...face, headYaw: face.headYaw - 0.11 * k, gazeX: clamp(face.gazeX - 0.45 * k, -1, 1), gazeY: clamp(face.gazeY + 0.45 * k, -1, 1), headPitch: face.headPitch + 0.06 * k };
      }

      // Haar: volgt het hoofd met vertraging en veert gedempt terug. Geen wind, alleen de eigen beweging.
      const head = face.headYaw * 42 + face.headRoll * 30;
      springStep(hair, head, 38, 0.42, dt);
      springStep(bang, head, 70, 0.5, dt);

      highlight = approach(highlight, gesture === "wijs" ? 1 : 0, 4, dt);
      return {
        face,
        left: leftPose,
        right: rightPose,
        hairLag: clamp(hair.x - head, -9, 9),
        bangLag: clamp(bang.x - head, -4, 4),
        highlight: clamp(highlight, 0, 1),
        leaf: 0.014 * Math.sin(t * 0.55) + 0.006 * Math.sin(t * 1.3 + 1),
        gesture,
      };
    },
  };
}
