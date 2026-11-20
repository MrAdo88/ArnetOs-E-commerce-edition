import { describe, expect, it } from "vitest";
import { approach, MAX_DT, safeDt, springStep, type Spring } from "./animationBlending";
import { createAriaController, gestureFor, gestureTargets, REST_LEFT, REST_RIGHT, type ControllerInput, type RigPose } from "./animationController";
import { applyExpression, EXPRESSIONS } from "./facialExpressions";
import { REST_POSE } from "../avatarAnimator";
import { createPerformanceMonitor } from "./performanceMonitor";
import { createQualityManager, tooSlow } from "./qualityManager";
import { drawCharacter, SHOULDER_RIGHT, solveElbow } from "./rig";
import { drawDynamicEnvironment, drawStaticEnvironment, SCENE_GRAPH } from "./scene";
import type { PerfStats } from "./performanceMonitor";

const input = (over: Partial<ControllerInput> = {}): ControllerInput => ({ activity: "rust", audio: null, viseme: null, moving: true, ...over });

/** Laat de regisseur `seconds` lopen op `fps` beelden per seconde; geeft elk beeld terug. */
function run(c: ReturnType<typeof createAriaController>, from: number, seconds: number, fps: number, make: (t: number) => ControllerInput): RigPose[] {
  const out: RigPose[] = [];
  for (let i = 1; i <= Math.round(seconds * fps); i++) {
    const t = from + i / fps;
    out.push(c.step(make(t), t));
  }
  return out;
}

describe("ARIA 2.5D: overgangen zijn tijdgebaseerd", () => {
  it("dezelfde beweging op 30, 60 en 120 beelden per seconde", () => {
    const after = (fps: number) => {
      let v = 0;
      const s: Spring = { x: 0, v: 0 };
      for (let i = 0; i < fps; i++) {
        v = approach(v, 1, 5, 1 / fps);
        springStep(s, 1, 70, 0.8, 1 / fps);
      }
      return [v, s.x];
    };
    const [a30, s30] = after(30), [a60, s60] = after(60), [a120, s120] = after(120);
    expect(a30).toBeCloseTo(a60, 6);
    expect(a60).toBeCloseTo(a120, 6);
    expect(Math.abs(s30 - s60)).toBeLessThan(0.01);
    expect(Math.abs(s60 - s120)).toBeLessThan(0.01);
  });

  it("na een pauze telt een stap hoogstens 0,1 seconde; een veer ontspoort nooit", () => {
    expect(safeDt(1, 61)).toBe(MAX_DT);
    expect(safeDt(null, 5)).toBeCloseTo(1 / 60);
    expect(safeDt(5, 4)).toBe(0);
    const s: Spring = { x: 0, v: 0 };
    springStep(s, 100, 5000, 0.1, 30);
    expect(Number.isFinite(s.x)).toBe(true);
    springStep(s, NaN, 70, 0.8, 0.016);
    expect(Number.isFinite(s.x) || Number.isNaN(s.x)).toBe(true);
  });

  it("de hele animatie loopt op 120 Hz even snel als op 60 Hz", () => {
    const at = (fps: number) => run(createAriaController(7), 0, 1.5, fps, () => input({ activity: "bezig" })).at(-1)!;
    const a = at(60), b = at(120);
    expect(Math.abs(a.left.x - b.left.x)).toBeLessThan(1.5);
    expect(Math.abs(a.left.y - b.left.y)).toBeLessThan(1.5);
    expect(Math.abs(a.face.headYaw - b.face.headYaw)).toBeLessThan(0.02);
  });
});

describe("ARIA 2.5D: gebaren volgen de echte toestand", () => {
  it("één gebaar per toestand; een fout krijgt nooit een vrolijk gebaar", () => {
    expect(gestureFor("bezig", false, 0, 1)).toBe("wijs");
    expect(gestureFor("wacht", false, 0, 1)).toBe("aandacht");
    expect(gestureFor("rust", true, 0, 1)).toBe("zwaai");
    expect(gestureFor("rust", false, 0, 1)).toBe("geen");
    expect(gestureFor("fout", true, 1, 1)).toBe("geen");
    expect(gestureFor("gepauzeerd", true, 1, 1)).toBe("geen");
    // Uitleggen alleen terwijl er echt geluid was.
    expect(gestureFor("spreekt", false, 0, 1)).toBe("geen");
    expect(gestureFor("spreekt", false, 0.5, 1)).toBe("uitleg");
    expect(gestureFor("luistert", false, 0.5, 1)).toBe("geen");
  });

  it("wijzen gebruikt de arm aan de kant van het hologram, uitleggen en zwaaien de andere", () => {
    expect(gestureTargets("wijs", 0, 0).left.point).toBe(1);
    expect(gestureTargets("wijs", 0, 0).right).toEqual(REST_RIGHT);
    expect(gestureTargets("uitleg", 0, 0.5).left).toEqual(REST_LEFT);
    expect(gestureTargets("zwaai", 0, 0).right.open).toBe(1);
  });

  it("bij een fout: bezorgd gezicht, geen glimlach, geen gloed, handen omlaag", () => {
    const end = run(createAriaController(3), 0, 3, 60, () => input({ activity: "fout" })).at(-1)!;
    expect(end.face.smile).toBeLessThan(0);
    expect(end.face.browTilt).toBeLessThan(-0.4);
    expect(end.face.glow).toBeLessThan(0.05);
    expect(end.gesture).toBe("geen");
    expect(end.right.y).toBeGreaterThan(300);
    expect(end.left.y).toBeGreaterThan(300);
  });

  it("taak uitvoeren: wijst naar het hologram, de regel licht op en hoofd en blik gaan mee", () => {
    const end = run(createAriaController(3), 0, 3, 60, () => input({ activity: "bezig" })).at(-1)!;
    expect(end.gesture).toBe("wijs");
    expect(end.left.y).toBeLessThan(230);
    expect(end.left.point).toBeGreaterThan(0.95);
    expect(end.highlight).toBeGreaterThan(0.9);
    expect(end.face.headYaw).toBeLessThan(-0.03);
    // Terug naar rust: hand zakt, de regel dooft.
    const c = createAriaController(3);
    run(c, 0, 2, 60, () => input({ activity: "bezig" }));
    const back = run(c, 2, 3, 60, () => input()).at(-1)!;
    expect(back.left.y).toBeGreaterThan(320);
    expect(back.highlight).toBeLessThan(0.02);
  });

  it("begroeten: zwaait één keer, met een glimlach, en houdt vanzelf op", () => {
    const c = createAriaController(5);
    c.greet();
    const frames = run(c, 0, 6, 60, () => input());
    expect(frames[60].gesture).toBe("zwaai");
    expect(Math.min(...frames.slice(30, 150).map((f) => f.right.y))).toBeLessThan(210);
    expect(frames[100].face.smile).toBeGreaterThan(0.6);
    expect(frames.at(-1)!.gesture).toBe("geen");
    expect(frames.at(-1)!.right.y).toBeGreaterThan(325);
  });
});

describe("ARIA 2.5D: lippen alleen op echt geluid", () => {
  it("zonder geluid blijft de mond dicht, ook als de toestand 'spreekt' is", () => {
    const frames = run(createAriaController(1), 0, 2, 60, () => input({ activity: "spreekt", audio: null }));
    expect(Math.max(...frames.map((f) => f.face.mouthOpen))).toBe(0);
    expect(frames.every((f) => f.gesture === "geen")).toBe(true);
    const silent = run(createAriaController(1), 0, 2, 60, () => input({ activity: "spreekt", audio: 0 }));
    expect(Math.max(...silent.map((f) => f.face.mouthOpen))).toBe(0);
  });

  it("de mond volgt het geluid en sluit weer als het stopt; de hand gaat alleen omhoog bij echt spreken", () => {
    const c = createAriaController(1);
    const loud = run(c, 0, 4, 60, (t) => input({ activity: "spreekt", audio: 0.5 + 0.3 * Math.sin(t * 20) }));
    expect(Math.max(...loud.map((f) => f.face.mouthOpen))).toBeGreaterThan(0.5);
    expect(loud.some((f) => f.gesture === "uitleg")).toBe(true);
    expect(Math.min(...loud.map((f) => f.right.y))).toBeLessThan(250);
    const quiet = run(c, 4, 1, 60, () => input({ activity: "spreekt", audio: 0 }));
    expect(quiet.at(-1)!.face.mouthOpen).toBeLessThan(0.01);
    // Microfoongeluid bij luisteren beweegt de mond nooit.
    const listen = run(createAriaController(1), 0, 1, 60, () => input({ activity: "luistert", audio: 0.9 }));
    expect(Math.max(...listen.map((f) => f.face.mouthOpen))).toBe(0);
  });
});

describe("ARIA 2.5D: geen sprongen", () => {
  it("bij elke wissel van toestand blijft het verschil tussen twee beelden klein", () => {
    const c = createAriaController(11);
    const order = ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "wacht", "fout", "rust", "bezig", "luistert"] as const;
    let t = 0, previous: RigPose | null = null, worstHand = 0, worstHead = 0, worstHair = 0;
    for (const activity of order) {
      // Wisselen midden in een beweging (na 0,7 s) = een onderbreking.
      for (const f of run(c, t, 0.7, 60, () => input({ activity, audio: activity === "spreekt" ? 0.6 : null }))) {
        if (previous) {
          worstHand = Math.max(worstHand, Math.hypot(f.left.x - previous.left.x, f.left.y - previous.left.y), Math.hypot(f.right.x - previous.right.x, f.right.y - previous.right.y));
          worstHead = Math.max(worstHead, Math.abs(f.face.headYaw - previous.face.headYaw), Math.abs(f.face.headRoll - previous.face.headRoll), Math.abs(f.face.headPitch - previous.face.headPitch));
          worstHair = Math.max(worstHair, Math.abs(f.hairLag - previous.hairLag));
        }
        previous = f;
      }
      t += 0.7;
    }
    expect(worstHand).toBeLessThan(9); // beeldpunten per beeld in een tafereel van 400 breed
    expect(worstHead).toBeLessThan(0.03); // radialen per beeld
    expect(worstHair).toBeLessThan(1.5);
  });

  it("het haar zwaait gedempt na en komt terug in rust; alles blijft eindig en begrensd", () => {
    const c = createAriaController(2);
    const frames = [...run(c, 0, 1, 60, () => input({ activity: "denkt" })), ...run(c, 1, 6, 60, () => input({ activity: "neutraal" as never, moving: true }))];
    const moving = run(createAriaController(2), 0, 8, 60, (t) => input({ activity: t < 2 ? "denkt" : "luistert" }));
    expect(Math.max(...moving.map((f) => Math.abs(f.hairLag)))).toBeGreaterThan(0.2);
    expect(Math.max(...moving.map((f) => Math.abs(f.hairLag)))).toBeLessThanOrEqual(9);
    expect(Math.abs(moving.at(-1)!.hairLag)).toBeLessThan(1);
    for (const f of [...frames, ...moving]) {
      for (const v of [f.hairLag, f.bangLag, f.highlight, f.leaf, f.left.x, f.left.y, f.right.x, f.right.y, ...Object.values(f.face)]) expect(Number.isFinite(v)).toBe(true);
    }
    // De bladeren bewegen hoogstens ±1,2 graden.
    expect(Math.max(...moving.map((f) => Math.abs(f.leaf)))).toBeLessThan(0.021);
  });

  it("beweging uit of noodstop: stilstaand in de rustpose", () => {
    const c = createAriaController(4);
    run(c, 0, 1, 60, () => input({ activity: "bezig" }));
    const still = c.step(input({ activity: "bezig", moving: false }), 1.1);
    expect(still.face).toEqual(REST_POSE);
    expect(still.left).toEqual(REST_LEFT);
    expect(still.highlight).toBe(0);
    expect(c.step(input({ activity: "gepauzeerd" }), 1.2).right).toEqual(REST_RIGHT);
  });

  it("uitdrukkingen mengen vloeiend en laten de mond-opening van het echte geluid met rust", () => {
    const base = { ...REST_POSE, mouthOpen: 0.4 };
    expect(applyExpression(base, EXPRESSIONS.blij, 0)).toBe(base);
    const half = applyExpression(base, EXPRESSIONS.bezorgd, 0.5);
    expect(half.smile).toBeCloseTo((REST_POSE.smile + EXPRESSIONS.bezorgd.smile!) / 2);
    expect(half.mouthOpen).toBe(0.4);
    expect(applyExpression(base, EXPRESSIONS.verward, 1).browL).toBeGreaterThan(applyExpression(base, EXPRESSIONS.verward, 1).browR);
  });
});

describe("ARIA 2.5D: meting en automatische kwaliteit", () => {
  it("de meting rekent met de echte tijden tussen beelden", () => {
    const m = createPerformanceMonitor();
    expect(m.stats().fps).toBe(0);
    for (let i = 0; i <= 120; i++) m.frame(i * (1000 / 60), 1.5);
    const s = m.stats();
    expect(s.fps).toBeCloseTo(60, 1);
    expect(s.frameMs).toBeCloseTo(16.67, 1);
    expect(s.drawMs).toBeCloseTo(1.5);
    expect(s.longFrames).toBe(0);
    // Een hapering van 120 ms telt als lang beeld en trekt het cijfer omlaag (niets wordt weggepoetst).
    m.frame(2000 + 120, 100);
    expect(m.stats().longFrames).toBe(1);
    expect(m.stats().fps).toBeLessThan(60);
    // Na een pauze telt de tussentijd niet mee.
    m.resume();
    m.frame(99999, 1);
    expect(m.stats().longFrames).toBe(1);
  });

  it("te traag = stap omlaag (eerst scherpte, dan 30 beelden), ruim snel genoeg = hoogstens twee keer terug omhoog", () => {
    const stats = (fps: number, drawMs: number): PerfStats => ({ fps, frameMs: 1000 / fps, p95Ms: 1000 / fps + 2, drawMs, longFrames: 0, samples: 60, memoryMb: null });
    expect(tooSlow("hoog", stats(60, 2))).toBe(false);
    expect(tooSlow("hoog", stats(40, 20))).toBe(true);
    expect(tooSlow("laag", stats(29, 20))).toBe(false);
    expect(tooSlow("hoog", { ...stats(40, 20), samples: 3 })).toBe(false);
    const q = createQualityManager();
    expect(q.observe(stats(40, 22))).toBeNull(); // één traag venster is nog geen reden
    expect(q.observe(stats(40, 22))).toBe("midden");
    q.observe(stats(35, 25));
    expect(q.observe(stats(35, 25))).toBe("laag");
    for (let i = 0; i < 5; i++) expect(q.observe(stats(15, 60))).toBeNull(); // lager dan "laag" bestaat niet
    expect(q.level()).toBe("laag");
    let ups = 0;
    for (let i = 0; i < 80; i++) if (q.observe(stats(60, 1))) ups++;
    expect(ups).toBe(2);
    expect(q.level()).toBe("hoog");
    q.observe(stats(30, 30));
    q.observe(stats(30, 30));
    for (let i = 0; i < 80; i++) q.observe(stats(60, 1));
    expect(q.level()).toBe("midden"); // niet eindeloos heen en weer
  });
});

/** Een nagebootst tekenvlak dat elke aanroep controleert: alle getallen moeten eindig zijn. */
function recorder() {
  const calls: string[] = [];
  const gradient = { addColorStop() {} };
  const ctx = new Proxy({} as Record<string, unknown>, {
    get(target, key: string) {
      if (key === "calls") return calls;
      if (key in target) return target[key];
      if (key.startsWith("create")) return () => gradient;
      return (...args: unknown[]) => {
        for (const a of args) if (typeof a === "number" && !Number.isFinite(a)) throw new Error(`${key} kreeg ${a}`);
        calls.push(key);
      };
    },
    set(target, key: string, value) {
      target[key] = value;
      return true;
    },
  });
  return ctx as unknown as CanvasRenderingContext2D & { calls: string[] };
}

describe("ARIA 2.5D: tafereel en rig", () => {
  it("de kamer is een vaste laag; alleen bladeren, hologramregel, ARIA en gloed zijn levend", () => {
    const vast = SCENE_GRAPH.filter((l) => l.kind === "vast").flatMap((l) => l.parts);
    const levend = SCENE_GRAPH.filter((l) => l.kind === "levend").flatMap((l) => l.parts);
    for (const part of ["skyline", "raamkozijn", "muur", "bureau", "stoel", "hologram", "lucht"]) expect(vast).toContain(part);
    for (const part of ["plantenbladeren", "achterhaar", "hand-links", "hand-rechts", "oogleden", "mond", "wenkbrauwen", "voorhaar"]) expect(levend).toContain(part);
    expect(vast.some((p) => levend.includes(p))).toBe(false);
    // De vaste kamer heeft geen invoer: geen pose, geen tijd. Hij kan dus niet meebewegen met ARIA.
    expect(drawStaticEnvironment.length).toBe(2);
  });

  it("de elleboog houdt de armlengtes vast en wijst naar beneden of naar buiten", () => {
    for (const [wx, wy] of [[346, 232], [342, 190], [308, 338], [334, 240], [300, 226], [500, 500]]) {
      const [ex, ey] = solveElbow(SHOULDER_RIGHT.x, SHOULDER_RIGHT.y, wx, wy, 1);
      expect(Math.hypot(ex - SHOULDER_RIGHT.x, ey - SHOULDER_RIGHT.y)).toBeCloseTo(60, 3);
      expect(ey).toBeGreaterThanOrEqual(SHOULDER_RIGHT.y - 30);
      expect(Number.isFinite(ex) && Number.isFinite(ey)).toBe(true);
    }
  });

  it("tekent elke toestand zonder ongeldige getallen (geen vervormde of verdwenen onderdelen)", () => {
    const c = recorder();
    drawStaticEnvironment(c, true);
    const background = c.calls.length;
    expect(background).toBeGreaterThan(200);
    const controller = createAriaController(9);
    controller.greet();
    let t = 0;
    for (const activity of ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "wacht", "fout"] as const) {
      for (const pose of run(controller, t, 1, 30, (now) => input({ activity, audio: activity === "spreekt" ? 0.5 + 0.5 * Math.sin(now * 30) : null }))) {
        drawDynamicEnvironment(c, pose.leaf, pose.highlight, t);
        drawCharacter(c, pose, true);
        drawCharacter(c, pose, false);
      }
      t += 1;
    }
    expect(c.calls.length).toBeGreaterThan(background + 10000);
  });
});
