import { describe, expect, it } from "vitest";
import { approach, MAX_DT, safeDt, springStep, type Spring } from "./animationBlending";
import { createAriaController, gestureFor, gestureTargets, REST_LEFT, REST_RIGHT, type ControllerInput, type RigPose } from "./animationController";
import { applyExpression, EXPRESSIONS } from "./facialExpressions";
import { REST_POSE } from "../avatarAnimator";
import { createPerformanceMonitor } from "./performanceMonitor";
import { createQualityManager, tooSlow } from "./qualityManager";
import { blinkShift, buildGrid, characterPoint, deformGrid, depthAt, headPoint, headWeight, irisCenter, JAW_DROP, lidsOf, yOnLine } from "./deform";
import { EYES, MOUTH, NOSE, RIG_H, RIG_W } from "./rigData";
import { QUALITY } from "./qualityManager";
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
    // Het laden van de pagina telt niet: de eerste drie vensters worden overgeslagen.
    for (let i = 0; i < 3; i++) expect(q.observe(stats(10, 80))).toBeNull();
    expect(q.observe(stats(40, 22))).toBeNull(); // één traag venster is nog geen reden
    expect(q.observe(stats(40, 22))).toBe("midden");
    q.observe(stats(35, 25));
    expect(q.observe(stats(35, 25))).toBe("laag");
    for (let i = 0; i < 5; i++) expect(q.observe(stats(15, 60))).toBeNull(); // lager dan "laag" bestaat niet
    expect(q.level()).toBe("laag");
    // Herstel na de drukte: na twee stappen omlaag duurt de eerste poging omhoog 48 ruime vensters.
    const until = () => { let n = 0; while (!q.observe(stats(60, 1))) if (++n > 1000) throw new Error("geen herstel"); return n + 1; };
    expect(until()).toBe(48);
    expect(q.level()).toBe("midden");
    expect(until()).toBe(48);
    expect(q.level()).toBe("hoog");
    // Haalt de computer het echt niet, dan wordt elke volgende poging later: niet eindeloos heen en weer.
    q.observe(stats(30, 30));
    expect(q.observe(stats(30, 30))).toBe("midden");
    expect(until()).toBe(96);
    q.observe(stats(30, 30));
    q.observe(stats(30, 30));
    expect(until()).toBe(192);
    q.observe(stats(30, 30));
    q.observe(stats(30, 30));
    expect(until()).toBe(240); // hoogstens vier minuten
    // Veel rekentijd per beeld is geen reden om omhoog te gaan.
    const busy = createQualityManager("laag");
    for (let i = 0; i < 300; i++) expect(busy.observe(stats(30, 20))).toBeNull();
  });
});

const face = (over: Partial<typeof REST_POSE> = {}) => ({ ...REST_POSE, ...over });
const at = (x: number, y: number, over: Partial<typeof REST_POSE> = {}, lower = false, hairLag = 0): [number, number] => {
  const out: [number, number] = [0, 0];
  characterPoint(x, y, { face: face(over), hairLag }, lower, out);
  return out;
};

describe("ARIA 2.5D: de rig vervormt de goedgekeurde afbeelding", () => {
  it("in rust blijft elk punt precies op zijn plek (het beeld is dan de master zelf)", () => {
    const grid = buildGrid(...QUALITY.hoog.grid);
    const target = new Float32Array(grid.rest.length);
    deformGrid(grid, { face: face(), hairLag: 0 }, false, target);
    let worst = 0;
    for (let i = 0; i < target.length; i++) worst = Math.max(worst, Math.abs(target[i] - grid.rest[i]));
    expect(worst).toBeLessThan(1e-3);
    const p: [number, number] = [0, 0];
    headPoint(517, 978, face(), p);
    expect(p).toEqual([517, 978]);
  });

  it("diepte: bij draaien schuift de neus het verst, de rand van het hoofd de andere kant op; het lichaam blijft staan", () => {
    expect(depthAt(NOSE[0], NOSE[1])).toBeGreaterThan(depthAt(400, 1100));
    expect(headWeight(900)).toBe(1);
    expect(headWeight(1800)).toBe(0);
    const yaw = { headYaw: 0.12 };
    const nose = at(NOSE[0], NOSE[1], yaw)[0] - NOSE[0];
    const cheek = at(420, 1150, yaw)[0] - 420;
    const backHair = at(250, 700, yaw)[0] - 250;
    expect(nose).toBeGreaterThan(15);
    expect(cheek).toBeGreaterThan(0);
    expect(cheek).toBeLessThan(nose);
    expect(backHair).toBeLessThan(0);
    // Hoodie en schouders: geen verplaatsing door het hoofd.
    expect(at(300, 1850, { headYaw: 0.3, headPitch: 0.2, headRoll: 0.2 })).toEqual([300, 1850]);
    // Knikken: omhoog kijken schuift de neus omhoog.
    expect(at(NOSE[0], NOSE[1], { headPitch: 0.1 })[1]).toBeLessThan(NOSE[1] - 8);
    // Ademen tilt de schouders iets op; de onderrand van het beeld blijft dicht.
    expect(at(600, 1500, { breath: 1 })[1]).toBeCloseTo(1495, 3);
    expect(at(600, RIG_H, { breath: 1 })[1]).toBe(RIG_H);
  });

  it("knipperen: de wimperrand zakt tot op het onderooglid; de wenkbrauw en de rest van het gezicht blijven staan", () => {
    for (const eye of [EYES.links, EYES.rechts]) {
      const lids = lidsOf(eye);
      expect(lids.upper[0]).toEqual(lids.lower[0]);
      expect(lids.upper.at(-1)).toEqual(lids.lower.at(-1));
      const x = (lids.x0 + lids.x1) / 2, up = yOnLine(lids.upper, x), low = yOnLine(lids.lower, x);
      expect(low - up).toBeGreaterThan(50);
      expect(low - at(x, up, { blink: 1 })[1]).toBeLessThan(2); // dicht (op minder dan een schermpunt na)
      expect(low - at(x, up, { blink: 1 })[1]).toBeGreaterThan(0);
      expect(at(x, up, { blink: 0.5 })[1]).toBeCloseTo((up + low) / 2, -1);
      expect(at(x, up - 14, { blink: 1 })[1]).toBeCloseTo(low - 14, -1); // de wimperrand gaat als geheel mee
      expect(at(x, up - 130, { blink: 1 })[1]).toBe(up - 130); // de wenkbrauw niet
      expect(at(x, low + 5, { blink: 1 })[1]).toBe(low + 5);
      expect(blinkShift(lids.x0 - 5, up, 1, lids)).toBe(0);
      expect(blinkShift(x, up, 0, lids)).toBe(0);
    }
    expect(at(NOSE[0], NOSE[1], { blink: 1 })).toEqual([NOSE[0], NOSE[1]]);
  });

  it("mond: alleen het deel onder de liplijn zakt, en alleen bij echt geluid (mouthOpen); de bovenlip blijft", () => {
    const x = 745, lip = yOnLine(MOUTH.liplijn, x);
    expect(at(x, lip + 2, { mouthOpen: 1 }, true)[1] - (lip + 2)).toBeGreaterThan(JAW_DROP * 0.8);
    expect(at(x, lip + 2, { mouthOpen: 0.5 }, true)[1] - (lip + 2)).toBeGreaterThan(JAW_DROP * 0.4);
    expect(at(x, lip - 2, { mouthOpen: 1 }, false)[1]).toBeCloseTo(lip - 2, 1); // bovenlip
    expect(at(x, lip + 2, { mouthOpen: 0 }, true)).toEqual([x, lip + 2]); // zonder geluid: dicht
    // Bij de mondhoeken en aan de onderrand loopt de beweging naar nul: geen scheur in de wang of de kin.
    expect(at(MOUTH.liplijn[0][0] + 1, MOUTH.liplijn[0][1] + 2, { mouthOpen: 1 }, true)[1] - (MOUTH.liplijn[0][1] + 2)).toBeLessThan(2.5);
    const low = yOnLine([...MOUTH.onder].reverse(), x);
    expect(Math.abs(at(x, low, { mouthOpen: 1 }, true)[1] - at(x, low, { mouthOpen: 1 }, false)[1])).toBeLessThan(0.01);
  });

  it("blik, wenkbrauwen en haar bewegen apart", () => {
    expect(irisCenter(EYES.links, face({ gazeX: 1 }))[0]).toBe(EYES.links.iris[0] + 15);
    expect(irisCenter(EYES.links, face({ gazeY: 1 }))[1]).toBe(EYES.links.iris[1] - 9);
    expect(irisCenter(EYES.rechts, face({ gazeX: 9 }))[0]).toBe(EYES.rechts.iris[0] + 15); // begrensd
    expect(at(470, 800, { browL: 1 })[1]).toBeLessThan(800 - 12);
    expect(Math.abs(at(945, 772, { browL: 1 })[1] - 772)).toBeLessThan(0.5); // de andere wenkbrauw niet
    // Bezorgd (schuin): de binnenkant van de wenkbrauwen gaat omhoog.
    expect(at(585, 812, { browTilt: -0.75 })[1]).toBeLessThan(812 - 8);
    // Haar: de punt van de losse krul zwaait, de haarwortel en het gezicht niet.
    expect(Math.abs(at(200, 1450, {}, false, 6)[0] - 200)).toBeGreaterThan(5);
    expect(at(200, 900, {}, false, 6)).toEqual([200, 900]);
    expect(at(690, 1450, {}, false, 6)).toEqual([690, 1450]);
  });

  it("geen vervormde gezichten: bij elke houding binnen de grenzen blijft het net heel (geen omgeklapte driehoeken, alles eindig)", () => {
    const grid = buildGrid(...QUALITY.hoog.grid);
    const target = new Float32Array(grid.rest.length);
    const controller = createAriaController(13);
    let t = 0, frames = 0;
    for (const activity of ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "wacht", "fout"] as const) {
      for (const pose of run(controller, t, 2, 15, (now) => input({ activity, audio: activity === "spreekt" ? 0.5 + 0.5 * Math.sin(now * 30) : null }))) {
        for (const lower of [false, true]) {
          deformGrid(grid, pose, lower, target);
          for (let i = 0; i < grid.indices.length; i += 3) {
            const a = grid.indices[i] * 2, b = grid.indices[i + 1] * 2, c = grid.indices[i + 2] * 2;
            const area = (target[b] - target[a]) * (target[c + 1] - target[a + 1]) - (target[c] - target[a]) * (target[b + 1] - target[a + 1]);
            if (!(area >= 0)) throw new Error(`omgeklapte of ongeldige driehoek bij ${activity} (oppervlak ${area}) op ${Math.round(grid.rest[a])},${Math.round(grid.rest[a + 1])} blink ${pose.face.blink.toFixed(2)}`);
          }
        }
        frames++;
      }
      t += 2;
    }
    expect(frames).toBe(240);
    // Uiterste standen tegelijk (meer dan de animator ooit geeft).
    deformGrid(grid, { face: face({ headYaw: 0.45, headPitch: -0.3, headRoll: 0.25, blink: 1, mouthOpen: 1, smile: 1, browL: 1, browR: -1, browTilt: -1 }), hairLag: 9 }, true, target);
    expect(target.every((v) => Number.isFinite(v))).toBe(true);
    expect(grid.rest[grid.rest.length - 2]).toBe(RIG_W);
  });
});

describe("ARIA 2.5D: splitsen bij de liplijn (PixiJS, B230)", () => {
  it("boven houdt alles behalve het gat (groen), onder alleen het deel onder de liplijn (rood); samen weer heel", async () => {
    const { applyMouthMask } = await import("./mouthSplit");
    // Vier pixels: buiten de mond, rand (rood half, groen niets), binnen (beide vol), alleen rood vol.
    const mask = new Uint8ClampedArray([0, 0, 0, 255, 128, 0, 0, 255, 255, 255, 0, 255, 255, 0, 0, 255]);
    const face = () => new Uint8ClampedArray([200, 150, 120, 255, 200, 150, 120, 255, 200, 150, 120, 255, 200, 150, 120, 255]);
    const up = face(), low = face();
    applyMouthMask(up, mask, "boven");
    applyMouthMask(low, mask, "onder");
    expect([up[3], up[7], up[11], up[15]]).toEqual([255, 255, 0, 255]);
    expect([low[3], low[7], low[11], low[15]]).toEqual([0, 128, 255, 255]);
    // Kleuren blijven onaangeroerd; alleen de doorzichtigheid verandert.
    expect([up[0], low[0]]).toEqual([200, 200]);
    // Samen (onder over boven) is elke pixel weer ondoorzichtig: in rust is het beeld de master.
    for (let i = 3; i < 16; i += 4) expect(low[i] + (up[i] * (255 - low[i])) / 255).toBeGreaterThanOrEqual(254);
    expect(() => applyMouthMask(face(), new Uint8ClampedArray(4), "boven")).toThrow();
  });

  it("het net voor de onderlip ligt precies over het mondvak", () => {
    const g = buildGrid(24, 14, MOUTH.vak);
    expect([g.rest[0], g.rest[1]]).toEqual([MOUTH.vak[0], MOUTH.vak[1]]);
    expect([g.rest[g.rest.length - 2], g.rest[g.rest.length - 1]]).toEqual([MOUTH.vak[2], MOUTH.vak[3]]);
  });
});
