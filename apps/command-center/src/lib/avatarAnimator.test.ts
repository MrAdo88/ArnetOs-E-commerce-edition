import { describe, expect, it } from "vitest";
import { AVATAR_PRESETS } from "./avatarCatalog";
import { lookFor, lookUniforms } from "./avatarLooks";
import { activityFromMotion, blinkCurve, createAnimator, REST_POSE, sanitizePose, seedFor, targetPose, type AvatarActivity, type AvatarPose } from "./avatarAnimator";
import { chooseQuality } from "./avatarSdfRenderer";

const ACTS: AvatarActivity[] = ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "fout", "wacht", "gepauzeerd", "neutraal"];
const finite = (p: AvatarPose) => Object.values(p).every((v) => Number.isFinite(v));

describe("levende avatars: animatie-engine", () => {
  it("geeft elk van de 26 personages een eigen uiterlijk", () => {
    const seen = new Set<string>();
    for (const a of AVATAR_PRESETS) {
      const u = lookUniforms(a.id)!;
      expect(u, a.id).not.toBeNull();
      expect([...u.skin, ...u.hair, ...u.cloth, ...u.accent, ...u.eye, ...u.lip, ...u.shape, ...u.face, ...u.style, ...u.acc].every(Number.isFinite), a.id).toBe(true);
      seen.add(JSON.stringify(u));
    }
    expect(seen.size).toBe(26);
    expect(lookUniforms("bestaat-niet")).toBeNull();
    expect(lookFor("malik").headphones && lookFor("nia").headphones).toBe(true); // urban creator / streamer
  });

  it("blijft bij elke activiteit en elk tijdstip eindig en binnen de grenzen", () => {
    for (const act of ACTS) for (const t of [0, 0.5, 17.3, 1e6, NaN, Infinity, -Infinity]) for (const audio of [null, 0, 0.5, 9, NaN, -3]) {
      const p = targetPose(act, t, audio);
      expect(finite(p), `${act} ${t} ${audio}`).toBe(true);
      expect(p.mouthOpen).toBeGreaterThanOrEqual(0);
      expect(p.mouthOpen).toBeLessThanOrEqual(1);
      expect(Math.abs(p.headYaw)).toBeLessThanOrEqual(0.45);
    }
    expect(sanitizePose({ headYaw: NaN, blink: Infinity, mouthOpen: -Infinity, smile: 99 })).toMatchObject({ headYaw: 0, blink: 0, mouthOpen: 0, smile: 1 });
  });

  it("beweegt de mond alleen op echt geluid (geen nep-lipsync)", () => {
    expect(targetPose("spreekt", 3, null).mouthOpen).toBe(0);
    expect(targetPose("spreekt", 3, 0).mouthOpen).toBe(0);
    expect(targetPose("spreekt", 3, 0.5).mouthOpen).toBeGreaterThan(0.5);
    for (const act of ACTS.filter((a) => a !== "spreekt")) expect(targetPose(act, 3, 0.9).mouthOpen, act).toBe(0);
  });

  it("gaat vloeiend over tussen toestanden, zonder sprongen", () => {
    const a = createAnimator(seedFor("maya"));
    let prev = a.step("rust", 0, null);
    const order: AvatarActivity[] = ["rust", "luistert", "denkt", "spreekt", "bezig", "voltooid", "fout", "wacht", "rust"];
    let t = 0;
    for (const act of order) for (let i = 0; i < 45; i++) {
      t += 1 / 30;
      const p = a.step(act, t, act === "spreekt" ? 0.5 + 0.4 * Math.sin(t * 20) : null);
      expect(finite(p)).toBe(true);
      // Per beeld (1/30 s) hooguit een kleine stap in houding; mond en ogen mogen sneller.
      expect(Math.abs(p.headYaw - prev.headYaw)).toBeLessThan(0.05);
      expect(Math.abs(p.headRoll - prev.headRoll)).toBeLessThan(0.05);
      expect(Math.abs(p.smile - prev.smile)).toBeLessThan(0.3);
      expect(Math.abs(p.browTilt - prev.browTilt)).toBeLessThan(0.3);
      prev = p;
    }
  });

  it("knippert echt, en twee avatars knipperen niet tegelijk", () => {
    expect(blinkCurve(-1)).toBe(0);
    expect(blinkCurve(0.07)).toBe(1);
    expect(blinkCurve(0.5)).toBe(0);
    expect(blinkCurve(NaN)).toBe(0);
    const closed = (id: string) => {
      const a = createAnimator(seedFor(id));
      const times: number[] = [];
      for (let i = 0; i < 30 * 30; i++) if (a.step("rust", i / 30, null).blink > 0.9) times.push(i);
      return times;
    };
    const x = closed("atlas"), y = closed("maya");
    expect(x.length).toBeGreaterThan(3);
    expect(y.length).toBeGreaterThan(3);
    expect(x.join()).not.toBe(y.join());
  });

  it("staat helemaal stil in de rustpose bij pauze, onbekende toestand of 'minder beweging'", () => {
    const a = createAnimator(7);
    for (let i = 0; i < 20; i++) a.step("voltooid", i / 30, null);
    expect(a.step("voltooid", 1, null, false)).toEqual(REST_POSE);
    expect(a.step("gepauzeerd", 2, 0.8)).toEqual(REST_POSE);
    expect(a.step("neutraal", 3, null)).toEqual(REST_POSE);
    expect(activityFromMotion("iets-onbekends")).toBe("neutraal");
    expect(activityFromMotion("luistert")).toBe("luistert");
    // Na een lange pauze (tabblad verborgen) geen sprong: de stap is begrensd.
    const b = createAnimator(9);
    const before = b.step("rust", 0, null);
    const after = b.step("denkt", 3600, null);
    expect(Math.abs(after.headYaw - before.headYaw)).toBeLessThan(0.1);
  });

  it("kiest de kwaliteit op echte meettijd en valt terug als de computer te traag is", () => {
    expect(chooseQuality(8)).toBe("hoog");
    expect(chooseQuality(40)).toBe("laag");
    expect(chooseQuality(200)).toBe("te_traag");
    expect(chooseQuality(NaN)).toBe("te_traag");
  });
});
