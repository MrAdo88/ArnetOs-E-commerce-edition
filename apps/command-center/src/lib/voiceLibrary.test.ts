import { describe, expect, it } from "vitest";
import { DEFAULT_LIBRARY_VOICE, LIB_PROFILES, localFor, localVoice, profileFor, route, voiceOptsFor } from "./voiceLibrary";
import { DEFAULT_WEERGAVE } from "./rules";
import type { Weergave } from "./types";

// Zelfde gevallen als crates/arnet-core/src/stembibliotheek.rs (B178).
const p = (id: string) => LIB_PROFILES.find((x) => x.id === id)!;

describe("Voice Library-regels (demo en spraakbalk volgen de kern)", () => {
  it("acht profielen; lokale terugval per taal en geslacht; geen Arabisch lokaal", () => {
    expect(LIB_PROFILES.map((x) => x.id)).toEqual(["voice_01", "voice_02", "voice_03", "voice_04", "voice_05", "voice_06", "voice_07", "voice_08"]);
    expect(p("voice_01").name).toBe("Documentary Deep NL");
    expect(localVoice(p("voice_01"), "nl")).toBe("nl_NL-pim-medium");
    expect(localVoice(p("voice_05"), "en")).toBe("en_GB-cori-medium");
    expect(localVoice(p("voice_03"), "en")).toBe("en_US-joe-medium");
    expect(localVoice(p("voice_05"), "ar")).toBeNull();
  });

  it("route: ElevenLabs alleen als het mag; anders eerlijk lokaal of niet beschikbaar", () => {
    const cfg = { ...DEFAULT_LIBRARY_VOICE, elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM" };
    expect(route(p("voice_01"), "nl", cfg, null, []).provider).toBe("elevenlabs");
    const r = route(p("voice_01"), "nl", cfg, "Bevestig eerst dat ElevenLabs geld kost", ["nl_NL-pim-medium"]);
    expect([r.provider, r.voice]).toEqual(["lokaal", "nl_NL-pim-medium"]);
    expect(route(p("voice_05"), "ar", DEFAULT_LIBRARY_VOICE, null, ["nl_BE-nathalie-medium"]).provider).toBe("geen");
  });

  it("agent: eigen profiel, anders de standaard; ElevenLabs-instellingen alleen met een stem-ID", () => {
    const w: Weergave = { ...DEFAULT_WEERGAVE, voice_default: "voice_02", voice_profiles: { aria: { voice_id: "", speed: 1, library: "voice_01" } }, voice_library: { voice_01: { ...DEFAULT_LIBRARY_VOICE, elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM", style: 0.3 } } };
    expect(profileFor(w, "aria")).toBe("voice_01");
    expect(profileFor(w, "marketing")).toBe("voice_02");
    expect(voiceOptsFor(w, "aria")).toEqual({ voice_id: "21m00Tcm4TlvDq8ikWAM", model: "eleven_v4", stability: 0.5, similarity: 0.75, style: 0.3 });
    expect(voiceOptsFor(w, "marketing")).toBeNull();
    expect(localFor(w, "aria", "nl")).toBe("nl_NL-pim-medium");
    expect(localFor({ ...DEFAULT_WEERGAVE }, "aria", "nl")).toBe("");
  });
});
