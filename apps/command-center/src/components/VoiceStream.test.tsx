import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import * as metrics from "../lib/voiceMetrics";

// Spraak per zin en onderbreken (B162), met een nagebootste geluidskaart en microfoon.

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: undefined });
});

function fakeAudio() {
  const procs: { onaudioprocess: ((e: unknown) => void) | null }[] = [];
  const sources: { onended: (() => void) | null; started: boolean; stopped: boolean }[] = [];
  class FakeCtx {
    sampleRate = 48000;
    destination = {};
    state = "running";
    createMediaStreamSource() {
      return { connect() {} };
    }
    createAnalyser() {
      return { fftSize: 512, frequencyBinCount: 256, smoothingTimeConstant: 0, connect() {}, getByteFrequencyData: (a: Uint8Array) => a.fill(120) };
    }
    createScriptProcessor() {
      const p = { onaudioprocess: null as ((e: unknown) => void) | null, connect() {} };
      procs.push(p);
      return p;
    }
    createBufferSource() {
      const s = {
        buffer: null,
        onended: null as (() => void) | null,
        started: false,
        stopped: false,
        connect() {},
        start() {
          s.started = true;
        },
        stop() {
          s.stopped = true;
        },
      };
      sources.push(s);
      return s;
    }
    currentTime = 0;
    createBuffer(_c: number, n: number) {
      const data = new Float32Array(n);
      return { getChannelData: () => data };
    }
    async decodeAudioData() {
      return {};
    }
    async resume() {}
    async close() {}
  }
  vi.stubGlobal("AudioContext", FakeCtx);
  vi.stubGlobal("requestAnimationFrame", (f: FrameRequestCallback) => setTimeout(() => f(0), 5) as unknown as number);
  vi.stubGlobal("cancelAnimationFrame", (id: number) => clearTimeout(id));
  Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() {} }] }) } });
  return { procs, sources };
}

async function setup(prepare?: (b: ReturnType<typeof createMockBackend>) => Promise<void>) {
  const audio = fakeAudio();
  const backend = createMockBackend();
  if (prepare) await prepare(backend);
  await backend.voiceInstallStt("base");
  await backend.voiceInstallEngine();
  const st = await backend.voiceStatus();
  await backend.voiceInstallVoice(st.voices.find((v) => v.lang === "nl")!.id);
  await backend.weergaveSave({ ...(await backend.weergaveGet()), voice_mic_ok: true, voice_reply: true });
  // Antwoord dat in stukken binnenkomt; het tweede stuk pas als de test dat toelaat.
  const spoken: string[] = [];
  const streamed: string[] = [];
  const stream = backend.voiceSpeakStream.bind(backend);
  backend.voiceSpeakStream = async (text, lang, speed, onAudio) => {
    streamed.push(text);
    return stream(text, lang, speed, onAudio);
  };
  const speak = backend.voiceSpeak.bind(backend);
  backend.voiceSpeak = async (text, voice, speed) => {
    spoken.push(text);
    return speak(text, voice, speed);
  };
  let release: () => void = () => undefined;
  const ask = backend.assistantAsk.bind(backend);
  let finished = false;
  backend.assistantAsk = async (agent, conv, text, onText) => {
    onText?.("Eerste zin.");
    await new Promise<void>((r) => (release = r));
    onText?.("Eerste zin. Tweede zin.");
    const v = await ask(agent, conv, text);
    const last = [...v.messages].reverse().find((m) => m.role === "assistent")!;
    last.content = "Eerste zin. Tweede zin. Derde zin.";
    finished = true;
    return v;
  };
  render(<App backend={backend} />);
  await screen.findByText("Systeemstatus");
  const rail = within(await screen.findByRole("complementary", { name: "Agents, stem en gesprek" }));
  const ptt = await rail.findByRole("button", { name: /Houd in om te praten/ });
  const talk = async () => {
    fireEvent.pointerDown(ptt);
    await rail.findByText("Microfoon aan");
    audio.procs.at(-1)!.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(48000).fill(0.2) } });
    fireEvent.pointerUp(ptt);
  };
  return { ...audio, backend, rail, ptt, talk, spoken, streamed, release: () => release(), isFinished: () => finished };
}

describe("ARIA spreekt per zin (B162)", () => {
  it("de eerste zin klinkt al voordat het hele antwoord binnen is; de rest volgt op volgorde, zonder dubbelingen", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    await t.talk();
    await waitFor(() => expect(t.sources.some((s) => s.started)).toBe(true));
    expect(t.spoken).toEqual(["Eerste zin."]);
    expect(t.isFinished()).toBe(false);
    expect(t.rail.getByRole("img", { name: /Spreekt/ })).toBeTruthy();
    // Meting: elke stap tot het eerste geluid is vastgelegd.
    const turn = metrics.voiceTurns().at(-1)!;
    for (const k of ["spraakEinde", "sttStart", "sttKlaar", "vraagStart", "eersteTekst", "eersteZin", "ttsStart", "ttsKlaar", "eersteGeluid"] as const) expect(turn.t[k], k).toBeTypeOf("number");
    expect(metrics.total(turn)).toBeGreaterThanOrEqual(0);
    t.release();
    for (let i = 0; i < 3; i++) {
      await waitFor(() => expect(t.sources[i]?.started).toBe(true));
      t.sources[i].onended?.();
    }
    await waitFor(() => expect(t.rail.getByRole("img", { name: /Stil · microfoon uit/ })).toBeTruthy());
    expect(t.spoken).toEqual(["Eerste zin.", "Tweede zin.", "Derde zin."]);
  });

  it("onderbreken: indrukken tijdens het voorlezen stopt meteen, en wat er nog binnenkomt van dat antwoord wordt niet uitgesproken", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    // Barge-in: opnieuw indrukken.
    fireEvent.pointerDown(t.ptt);
    expect(t.sources[0].stopped).toBe(true);
    expect(metrics.voiceTurns().at(-1)?.interrupted).toBe(true);
    expect(metrics.voiceTurns().at(-1)?.stopMs).toBeLessThan(200);
    await t.rail.findByText("Microfoon aan");
    // Het oude antwoord komt nu pas helemaal binnen: niets daarvan mag nog klinken.
    t.release();
    await waitFor(() => expect(t.isFinished()).toBe(true));
    await new Promise((r) => setTimeout(r, 50));
    expect(t.spoken).toEqual(["Eerste zin."]);
    expect(t.sources.filter((s) => s.started)).toHaveLength(1);
  });
});

describe("ElevenLabs en stemprofielen (B162)", () => {
  const eleven = async (b: ReturnType<typeof createMockBackend>, limit = 10000) => {
    await b.setSecret("elevenlabs_api_key", "test-sleutel");
    const st = await b.getSettings();
    await b.patchSettings({ revision: st.revision ?? "", voice_tts_provider: "elevenlabs", elevenlabs_ok: true, elevenlabs_voice_id: "21m00Tcm4TlvDq8ikWAM", elevenlabs_max_chars: limit });
  };

  it("met ElevenLabs gekozen wordt per zin gestreamd en direct afgespeeld", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => eleven(b));
    await t.talk();
    await waitFor(() => expect(t.streamed).toEqual(["Eerste zin."]));
    expect(t.spoken).toEqual([]);
    await waitFor(() => expect(t.sources.some((s) => s.started)).toBe(true));
    expect(metrics.voiceTurns().at(-1)?.tts).toBe("ElevenLabs Flash v2.5");
    t.release();
  });

  it("boven de maandgrens leest Piper voor (gratis), met de reden in de diagnose; nooit stil betalen", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => eleven(b, 3));
    await t.talk();
    await waitFor(() => expect(t.spoken).toEqual(["Eerste zin."]));
    expect(metrics.voiceTurns().at(-1)?.tts).toMatch(/^Piper \(ElevenLabs: De maandgrens/);
    t.release();
  });

});
