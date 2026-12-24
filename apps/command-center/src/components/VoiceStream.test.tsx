import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import * as metrics from "../lib/voiceMetrics";
import { closeAudio } from "../lib/voice";
import { noteBargeInterrupt, resetVadSession, vadPlatformBlock, vadSessionOff } from "../lib/bargeVad";

// Spraak per zin en onderbreken (B177), met een nagebootste geluidskaart en microfoon.

afterEach(() => {
  cleanup();
  closeAudio();
  vi.unstubAllGlobals();
  Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: undefined });
});

function fakeAudio() {
  const procs: { onaudioprocess: ((e: unknown) => void) | null }[] = [];
  const sources: { onended: (() => void) | null; started: boolean; stopped: boolean }[] = [];
  // Niveau dat de nagebootste microfoon hoort (0–255); afspelen staat altijd op 120.
  const mic = { level: 120 };
  class FakeCtx {
    isMic = false;
    sampleRate = 48000;
    destination = {};
    state = "running";
    createMediaStreamSource() {
      this.isMic = true;
      return { connect() {} };
    }
    createAnalyser() {
      const isMic = this.isMic;
      return { fftSize: 512, frequencyBinCount: 256, smoothingTimeConstant: 0, connect() {}, getByteFrequencyData: (a: Uint8Array) => a.fill(isMic ? mic.level : 120) };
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
  return { procs, sources, mic };
}

async function setup(prepare?: (b: ReturnType<typeof createMockBackend>) => Promise<void>, extra: { voice_barge_in?: boolean } = {}) {
  const audio = fakeAudio();
  const backend = createMockBackend();
  if (prepare) await prepare(backend);
  await backend.voiceInstallStt("base");
  await backend.voiceInstallEngine();
  const st = await backend.voiceStatus();
  await backend.voiceInstallVoice(st.voices.find((v) => v.lang === "nl")!.id);
  await backend.weergaveSave({ ...(await backend.weergaveGet()), voice_mic_ok: true, voice_reply: true, ...extra });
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
  const asked: string[] = [];
  backend.assistantAsk = async (agent, conv, text, onText) => {
    asked.push(text);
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
  return { ...audio, backend, rail, ptt, talk, spoken, streamed, asked, release: () => release(), isFinished: () => finished };
}

describe("ARIA spreekt per zin (B177)", () => {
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

  it("ARIA praat uit (B239): indrukken tijdens het voorlezen onderbreekt haar niet; Stop wel", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    // Opnieuw indrukken: ARIA praat gewoon door en de gebruiker krijgt uitleg.
    fireEvent.pointerDown(t.ptt);
    fireEvent.pointerUp(t.ptt);
    expect(t.sources[0].stopped).toBe(false);
    expect(t.rail.queryByText("Microfoon aan")).toBeNull();
    expect(t.rail.getByLabelText("Spraakhint").textContent).toMatch(/ARIA praat nog/);
    // De rest van het antwoord wordt gewoon uitgesproken.
    t.release();
    for (let i = 0; i < 3; i++) {
      await waitFor(() => expect(t.sources[i]?.started).toBe(true));
      t.sources[i].onended?.();
    }
    expect(t.spoken).toEqual(["Eerste zin.", "Tweede zin.", "Derde zin."]);
    await waitFor(() => expect(t.rail.getByRole("img", { name: /Stil · microfoon uit/ })).toBeTruthy());
  });

  it("Stop onderbreekt meteen, en wat er nog binnenkomt van dat antwoord wordt niet uitgesproken", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    fireEvent.click(t.rail.getByRole("button", { name: "Stoppen" }));
    expect(t.sources[0].stopped).toBe(true);
    t.release();
    await waitFor(() => expect(t.isFinished()).toBe(true));
    await new Promise((r) => setTimeout(r, 50));
    expect(t.spoken).toEqual(["Eerste zin."]);
    expect(t.sources.filter((s) => s.started)).toHaveLength(1);
  });
});

describe("Gesprek zonder knop (B239)", () => {
  it("na een klik luistert ARIA vanzelf, de vraag gaat weg na een korte stilte, na haar antwoord luistert ze weer; lang niets = pauze", async () => {
    const t = await setup();
    t.mic.level = 0;
    fireEvent.click(t.rail.getByRole("button", { name: "Gesprek starten" }));
    await t.rail.findByText("Microfoon aan");
    // De gebruiker praat even, en zwijgt dan: geen knop nodig.
    t.mic.level = 255;
    t.procs.at(-1)!.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(48000).fill(0.2) } });
    await new Promise((r) => setTimeout(r, 400));
    t.mic.level = 0;
    await waitFor(() => expect(t.asked).toHaveLength(1), { timeout: 4000 });
    // ARIA antwoordt en praat helemaal uit.
    t.release();
    for (let i = 0; i < 3; i++) {
      await waitFor(() => expect(t.sources[i]?.started).toBe(true));
      t.sources[i].onended?.();
    }
    expect(t.spoken).toEqual(["Eerste zin.", "Tweede zin.", "Derde zin."]);
    // Daarna gaat de microfoon vanzelf weer open.
    await t.rail.findByText("Microfoon aan", undefined, { timeout: 3000 });
    // Tien seconden niets: het gesprek pauzeert, er wordt niets verstuurd.
    await waitFor(() => expect(t.rail.getByLabelText("Spraakhint").textContent).toMatch(/Gesprek gepauzeerd/), { timeout: 13000 });
    expect(t.asked).toHaveLength(1);
    expect(t.rail.getByRole("button", { name: "Gesprek starten" })).toBeTruthy();
  }, 25000);
});

describe("Onderbreken met je stem (B183)", () => {
  it("uit (standaard): de microfoon luistert niet mee terwijl ARIA spreekt", async () => {
    const t = await setup();
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await new Promise((r) => setTimeout(r, 50));
    expect(t.rail.queryByText("Microfoon luistert mee")).toBeNull();
    t.release();
  });

  it("aan: echo van ARIA onderbreekt niet; doorheen praten stopt ARIA en wordt de nieuwe vraag", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(undefined, { voice_barge_in: true });
    // De echo staat al zacht (40) voordat ARIA begint te spreken. Stond de microfoon tot na de start nog op
    // het beginniveau (120, even hard als het afspelen), dan leerde de detector in zijn eerste meting een
    // echo-koppeling van 1; onder belasting kwam die zachte echo pas ná de leerperiode van 0,4 s, en dan
    // kon zelfs niveau 255 de drempel niet meer halen (haperende test, B183/B377).
    t.mic.level = 40;
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    // Alleen echo (zachter dan het afspelen): leren, niet onderbreken.
    t.mic.level = 40;
    await new Promise((r) => setTimeout(r, 700));
    expect(t.sources[0].stopped).toBe(false);
    // De gebruiker praat erdoorheen.
    t.mic.level = 255;
    await waitFor(() => expect(t.sources[0].stopped).toBe(true));
    expect(metrics.voiceTurns().at(-1)?.interrupted).toBe(true);
    await t.rail.findByText("Microfoon aan");
    t.mic.level = 255;
    t.procs.at(-1)!.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(48000).fill(0.2) } });
    // Stilte: de vraag gaat vanzelf weg (geen knop nodig).
    t.mic.level = 0;
    await waitFor(() => expect(t.rail.queryByText("Microfoon aan")).toBeNull(), { timeout: 4000 });
    // Het oude antwoord komt nu pas helemaal binnen; daarna gaat de nieuwe vraag (in de wachtrij) weg.
    t.release();
    await waitFor(() => expect(t.asked).toHaveLength(2), { timeout: 4000 });
    await new Promise((r) => setTimeout(r, 50));
    expect(t.spoken[0]).toBe("Eerste zin.");
    expect(t.spoken.filter((x) => x === "Tweede zin.")).toHaveLength(0);
   }, 20000);
});

describe("Onderbreken op spraakdetectie (B377)", () => {
  beforeEach(() => resetVadSession());
  /** Microfoon waarvan de webweergave meldt dat de echo-onderdrukking aan staat (of niets meldt). */
  const micWithAec = (aec: boolean | undefined) =>
    Object.defineProperty(navigator, "mediaDevices", {
      configurable: true,
      value: { getUserMedia: async () => ({ getTracks: () => [{ stop() {} }], getAudioTracks: () => [{ label: "", getSettings: () => (aec === undefined ? {} : { echoCancellation: aec }) }] }) },
    });
  const chunk = (t: Awaited<ReturnType<typeof setup>>, v: number) => t.procs.at(-1)!.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(4800).fill(v) } });
  const ON = "spraakdetectie + geluidsniveau (echo-onderdrukking aan volgens de webweergave, niet gemeten)";
  /** Telt de oproepen naar de spraakdetectie (en laat ze verder door de demo-backend afhandelen). */
  const count = (t: Awaited<ReturnType<typeof setup>>) => {
    const n = { begin: 0, push: 0, end: 0 };
    const b = t.backend;
    const [begin, push, end] = [b.voiceBargeBegin.bind(b), b.voiceBargePush.bind(b), b.voiceBargeEnd.bind(b)];
    b.voiceBargeBegin = async () => {
      n.begin++;
      return begin();
    };
    b.voiceBargePush = async (a) => {
      n.push++;
      return push(a);
    };
    b.voiceBargeEnd = async () => {
      n.end++;
      return end();
    };
    return n;
  };
  const start = async (aec: boolean | undefined) => {
    const t = await setup((b) => b.voiceInstallStt("vad"), { voice_barge_in: true });
    const n = count(t);
    micWithAec(aec);
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    return { t, n };
  };

  it("met gemelde echo-onderdrukking: zachte maar echte spraak onderbreekt via de spraakdetectie in de kern", async () => {
    metrics.clearVoiceMetrics();
    const { t, n } = await start(true);
    // Alleen zachte echo (onder de niveaudetector, en stil voor de spraakdetectie): niet onderbreken.
    t.mic.level = 40;
    for (let i = 0; i < 6; i++) {
      chunk(t, 0.01);
      await new Promise((r) => setTimeout(r, 110));
    }
    expect(t.sources[0].stopped).toBe(false);
    expect(n.push).toBeGreaterThan(0);
    expect(metrics.voiceTurns().at(-1)?.barge).toBe(ON);
    // De gebruiker praat erdoorheen, net zo zacht als de echo voor de niveaudetector: de spraakdetectie hoort het.
    for (let i = 0; i < 20 && !t.sources[0].stopped; i++) {
      chunk(t, 0.2);
      await new Promise((r) => setTimeout(r, 110));
    }
    expect(t.sources[0].stopped).toBe(true);
    expect(metrics.voiceTurns().at(-1)?.interrupted).toBe(true);
    expect(metrics.voiceTurns().at(-1)?.bargeVia).toBe("spraakdetectie");
    // Na het onderbreken wordt de detectie vrijgegeven.
    await waitFor(() => expect(n.end).toBe(1));
    // Stemprestaties: eerlijk hoe het onderbreken werkte.
    const perf = within(await screen.findByRole("region", { name: "Stemprestaties" }));
    expect(perf.getByText("Onderbreken", { selector: "dt" }).nextElementSibling?.textContent).toBe(`${ON} · laatst opgemerkt door spraakdetectie`);
    t.release();
  }, 20000);

  it("echo die de detectie in de eerste 0,3 s voor spraak houdt, onderbreekt niet (vangnet: eerste 0,5 s telt niet)", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => b.voiceInstallStt("vad"), { voice_barge_in: true });
    let first = 0;
    t.backend.voiceBargePush = async () => {
      if (!first) first = performance.now();
      return performance.now() - first < 300;
    };
    micWithAec(true);
    // Zachte echo al vóór het spreken, zie de test van B183 hierboven.
    t.mic.level = 40;
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    for (let i = 0; i < 10; i++) {
      chunk(t, 0.2);
      await new Promise((r) => setTimeout(r, 110));
    }
    expect(first).toBeGreaterThan(0);
    expect(t.sources[0].stopped).toBe(false);
    t.release();
  }, 20000);

  it("één los stuk \"spraak\" onderbreekt niet; pas twee achter elkaar", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => b.voiceInstallStt("vad"), { voice_barge_in: true });
    let i = 0;
    // Na de beginperiode: spraak, stil, spraak, stil, … (nooit twee achter elkaar).
    t.backend.voiceBargePush = async () => ++i > 8 && i % 2 === 0;
    micWithAec(true);
    // Zachte echo al vóór het spreken, zie de test van B183 hierboven.
    t.mic.level = 40;
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    for (let k = 0; k < 16; k++) {
      chunk(t, 0.2);
      await new Promise((r) => setTimeout(r, 110));
    }
    expect(i).toBeGreaterThan(10);
    expect(t.sources[0].stopped).toBe(false);
    t.release();
  }, 20000);

  it("twee keer vlak na het begin onderbroken: spraakdetectie uit voor de rest van de sessie, eerlijk in de diagnose", async () => {
    metrics.clearVoiceMetrics();
    noteBargeInterrupt("spraakdetectie", 900);
    noteBargeInterrupt("geluidsniveau", 900); // telt niet: dat was de niveaudetector
    noteBargeInterrupt("spraakdetectie", 2400); // telt niet: niet vlak na het begin
    expect(vadSessionOff()).toBe(false);
    noteBargeInterrupt("spraakdetectie", 1200);
    expect(vadSessionOff()).toBe(true);
    const { t, n } = await start(true);
    await waitFor(() =>
      expect(metrics.voiceTurns().at(-1)?.barge).toBe(
        "alleen geluidsniveau: spraakdetectie uit voor deze sessie (ARIA werd twee keer vlak na het begin onderbroken, mogelijk door haar eigen echo)",
      ),
    );
    expect(n.begin).toBe(0);
    t.release();
  }, 20000);

  it("op Linux (WebKitGTK) staat de spraakdetectie uit tot gemeten", async () => {
    metrics.clearVoiceMetrics();
    expect(vadPlatformBlock("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)")).toBe("spraakdetectie uit op Linux: echo-onderdrukking niet bevestigd");
    expect(vadPlatformBlock("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/131.0")).toBeNull();
    expect(vadPlatformBlock("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15")).toBeNull();
    const ua = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(navigator), "userAgent");
    Object.defineProperty(navigator, "userAgent", { configurable: true, value: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)" });
    try {
      const { t, n } = await start(true);
      await waitFor(() => expect(metrics.voiceTurns().at(-1)?.barge).toBe("alleen geluidsniveau: spraakdetectie uit op Linux: echo-onderdrukking niet bevestigd"));
      expect(n.begin).toBe(0);
      t.release();
    } finally {
      delete (navigator as { userAgent?: string }).userAgent;
      if (ua) expect(navigator.userAgent).not.toMatch(/X11; Linux/);
    }
  }, 20000);

  it("zonder gemelde echo-onderdrukking: geen spraakdetectie (die zou ARIA zelf horen), alleen het geluidsniveau", async () => {
    metrics.clearVoiceMetrics();
    const { t, n } = await start(undefined);
    await waitFor(() => expect(metrics.voiceTurns().at(-1)?.barge).toBe("alleen geluidsniveau: echo-onderdrukking niet gemeld door de webweergave"));
    expect(n.begin).toBe(0);
    t.release();
  }, 20000);

  it("echo-onderdrukking uitdrukkelijk uit: ook geen spraakdetectie", async () => {
    metrics.clearVoiceMetrics();
    const { t, n } = await start(false);
    await waitFor(() => expect(metrics.voiceTurns().at(-1)?.barge).toBe("alleen geluidsniveau: echo-onderdrukking staat uit door de webweergave"));
    expect(n.begin).toBe(0);
    t.release();
  }, 20000);

  it("aan het eind van het antwoord wordt de detectie vrijgegeven", async () => {
    metrics.clearVoiceMetrics();
    const { t, n } = await start(true);
    await waitFor(() => expect(n.begin).toBe(1));
    await waitFor(() => expect(metrics.voiceTurns().at(-1)?.barge).toBe(ON));
    t.release();
    // Het antwoord is klaar met afspelen: de microfoon luistert niet meer mee en de detectie is vrij.
    for (let i = 0; i < 3; i++) {
      await waitFor(() => expect(t.sources[i]?.started).toBe(true));
      t.sources[i].onended?.();
    }
    await waitFor(() => expect(t.rail.queryByText("Microfoon luistert mee")).toBeNull(), { timeout: 4000 });
    await waitFor(() => expect(n.end).toBe(1));
  }, 20000);

  it("lukt het starten van de detectie niet, dan blijft de niveaudetector werken en staat het in de diagnose", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => b.voiceInstallStt("vad"), { voice_barge_in: true });
    let ended = 0;
    t.backend.voiceBargeBegin = async () => {
      throw "niet opnieuw geprobeerd (eerder: model kapot)";
    };
    t.backend.voiceBargeEnd = async () => {
      ended++;
    };
    micWithAec(true);
    // Zachte echo al vóór het spreken, zie de test van B183 hierboven.
    t.mic.level = 40;
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    await new Promise((r) => setTimeout(r, 700));
    expect(metrics.voiceTurns().at(-1)?.barge).toBe("alleen geluidsniveau: spraakdetectie mislukt (niet opnieuw geprobeerd (eerder: model kapot))");
    expect(ended).toBe(0);
    t.mic.level = 255;
    await waitFor(() => expect(t.sources[0].stopped).toBe(true));
    expect(metrics.voiceTurns().at(-1)?.bargeVia).toBe("geluidsniveau");
    t.release();
  }, 20000);

  it("valt de detectie onderweg uit, dan wordt ze vrijgegeven en blijft de niveaudetector werken", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup((b) => b.voiceInstallStt("vad"), { voice_barge_in: true });
    const n = count(t);
    t.backend.voiceBargePush = async () => {
      throw "het onderbreekprogramma stopte";
    };
    micWithAec(true);
    // Zachte echo al vóór het spreken, zie de test van B183 hierboven.
    t.mic.level = 40;
    await t.talk();
    await waitFor(() => expect(t.sources[0]?.started).toBe(true));
    await t.rail.findByText("Microfoon luistert mee");
    // Eén stuk geluid naar de (kapotte) detectie; daarna even alleen echo, zoals in de test van B183.
    chunk(t, 0.01);
    await new Promise((r) => setTimeout(r, 700));
    expect(metrics.voiceTurns().at(-1)?.barge).toBe("alleen geluidsniveau: spraakdetectie mislukt (het onderbreekprogramma stopte)");
    expect(n.end).toBe(1);
    expect(t.sources[0].stopped).toBe(false);
    t.mic.level = 255;
    await waitFor(() => expect(t.sources[0].stopped).toBe(true));
    expect(metrics.voiceTurns().at(-1)?.bargeVia).toBe("geluidsniveau");
    t.release();
  }, 20000);
});

describe("Welke spraakherkenning echt gebruikt werd (B362)", () => {
  it("de statusregel en de stemdiagnose noemen de motor van de kern, en een mislukte Parakeet eerlijk", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    const info = () => t.rail.getByText("Spraak", { selector: "dt" }).nextElementSibling?.textContent;
    // Vóór de eerste vraag: wat de kern zal kiezen (in de demo is alleen Whisper base geïnstalleerd).
    expect(info()).toBe("Whisper base (lokaal)");
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l) => ({
      ...(await orig(a, l)),
      model: "small",
      engine: "whisper-server",
      fallback: "Parakeet TDT v3 mislukte (Parakeet gaf een fout: kapot); Whisper gebruikt",
    });
    await t.talk();
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(info()).toBe("Whisper small (lokaal, laatst gebruikt) · Parakeet TDT v3 mislukte (Parakeet gaf een fout: kapot); Whisper gebruikt");
    expect(metrics.voiceTurns().at(-1)?.stt).toMatch(/^small · blijvend geladen · terugval: Parakeet TDT v3 mislukte/);
    t.release();
  }, 20000);
});

describe("Eigen woorden in de stemdiagnose (B371)", () => {
  it("een verbeterde naam staat met de oorspronkelijke tekst in de stemdiagnose", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(async (b) => {
      const st = await b.getSettings();
      await b.patchSettings({ revision: st.revision ?? "", voice_stt_mode: "nauwkeurig" });
    });
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l) => ({ ...(await orig(a, l)), text: "Hoeveel Lumora lampen?", corrected_from: "Hoeveel loe mora lampen?" });
    await t.talk();
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(t.asked[0]).toBe("Hoeveel Lumora lampen?");
    expect(metrics.voiceTurns().at(-1)?.stt).toContain('verbeterd: "Hoeveel loe mora lampen?" → "Hoeveel Lumora lampen?"');
    t.release();
  }, 20000);
});

describe("Parakeet blijvend geladen in de stemdiagnose (B373)", () => {
  it("de motor heet 'blijvend geladen' in de stemdiagnose", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(async (b) => {
      const st = await b.getSettings();
      await b.patchSettings({ revision: st.revision ?? "", voice_stt_mode: "nauwkeurig" });
    });
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l) => ({ ...(await orig(a, l)), model: "parakeet", engine: "sherpa-parakeet-blijvend" });
    await t.talk();
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(metrics.voiceTurns().at(-1)?.stt).toBe("parakeet · Parakeet TDT v3 (blijvend geladen)");
    t.release();
  }, 20000);
});

describe("Meeschrijven met Kroko NL (B375)", () => {
  it("tijdens het praten staat de tussentekst van Kroko er; de eindtekst blijft van de gewone herkenning", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(async (b) => {
      await b.voiceInstallStt("kroko");
      await b.weergaveSave({ ...(await b.weergaveGet()), voice_live_kroko: true });
    });
    const pushed: number[] = [];
    let ended = 0;
    const end = t.backend.voiceLiveEnd.bind(t.backend);
    t.backend.voiceLiveEnd = async () => {
      ended++;
      return end();
    };
    const push = t.backend.voiceLivePush.bind(t.backend);
    t.backend.voiceLivePush = async (a) => {
      pushed.push(a.length);
      return push(a);
    };
    fireEvent.pointerDown(t.ptt);
    await t.rail.findByText("Microfoon aan");
    const proc = t.procs.at(-1)!;
    t.mic.level = 255;
    for (let i = 0; i < 10; i++) proc.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(4800).fill(0.2) } });
    expect(await t.rail.findByLabelText("Voorlopig verstaan", {}, { timeout: 3000 })).toHaveProperty("textContent", expect.stringMatching(/Voorlopig: hoe/));
    fireEvent.pointerUp(t.ptt);
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(t.asked[0]).toBe("Hoe ging de verkoop deze week?");
    expect(pushed.length).toBeGreaterThan(0);
    expect(metrics.voiceTurns().at(-1)?.stt).toMatch(/meeschrijven: Kroko NL/);
    // Bij loslaten wordt de stream één keer vrijgegeven; daarna weigert de demo-backend (net als arnet-kroko) een los stuk.
    await waitFor(() => expect(ended).toBe(1));
    await expect(push("UklGRg==")).rejects.toBe("eerst BEGIN");
    t.release();
  }, 20000);

  it("valt Kroko uit, dan gaat het gesprek gewoon door en staat het eerlijk in de diagnose", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(async (b) => {
      await b.voiceInstallStt("kroko");
      await b.weergaveSave({ ...(await b.weergaveGet()), voice_live_kroko: true });
    });
    t.backend.voiceLiveBegin = async () => {
      throw "het meeschrijfprogramma stopte";
    };
    await t.talk();
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(metrics.voiceTurns().at(-1)?.stt).toMatch(/meeschrijven mislukt: het meeschrijfprogramma stopte/);
    t.release();
  }, 20000);
});

describe("Meeschrijvende herkenning (B183)", () => {
  it("bij een pauze wordt het eerste stuk al herkend terwijl je praat; daarna alleen het laatste stukje", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup();
    const calls: number[] = [];
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l) => {
      calls.push(performance.now());
      return orig(a, l);
    };
    fireEvent.pointerDown(t.ptt);
    await t.rail.findByText("Microfoon aan");
    const proc = t.procs.at(-1)!;
    const chunk = () => proc.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(4800).fill(0.2) } });
    // 1,8 s praten, 0,5 s pauze, weer praten.
    t.mic.level = 255;
    for (let i = 0; i < 18; i++) chunk();
    await new Promise((r) => setTimeout(r, 1800));
    t.mic.level = 0;
    for (let i = 0; i < 5; i++) chunk();
    await new Promise((r) => setTimeout(r, 600));
    // Het eerste stuk is al herkend, nog vóór het loslaten.
    await waitFor(() => expect(calls.length).toBe(1));
    expect(await t.rail.findByLabelText("Voorlopig verstaan")).toHaveProperty("textContent", expect.stringMatching(/Voorlopig: Hoe ging de verkoop/));
    t.mic.level = 255;
    for (let i = 0; i < 10; i++) chunk();
    fireEvent.pointerUp(t.ptt);
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(calls.length).toBe(2);
    expect(t.asked[0]).toBe("Hoe ging de verkoop deze week? Hoe ging de verkoop deze week?");
    expect(metrics.voiceTurns().at(-1)?.stt).toMatch(/meeschrijvend \(2 stukken\)/);
    t.release();
  }, 20000);

  it("stand \"nauwkeurig\": geen stukken, één keer de hele opname", async () => {
    const t = await setup(async (b) => {
      const st = await b.getSettings();
      await b.patchSettings({ revision: st.revision ?? "", voice_stt_mode: "nauwkeurig" });
    });
    let n = 0;
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l) => {
      n++;
      return orig(a, l);
    };
    fireEvent.pointerDown(t.ptt);
    await t.rail.findByText("Microfoon aan");
    t.mic.level = 255;
    await new Promise((r) => setTimeout(r, 1700));
    t.mic.level = 0;
    await new Promise((r) => setTimeout(r, 500));
    t.procs.at(-1)!.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(48000).fill(0.2) } });
    fireEvent.pointerUp(t.ptt);
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(n).toBe(1);
    t.release();
  }, 20000);
});

describe("Online herkenning (OpenAI) en wat lokaal blijft (B388)", () => {
  const online = async (b: ReturnType<typeof createMockBackend>) => {
    await b.setSecret("openai_api_key", "sk-test-nep");
    const st = await b.getSettings();
    await b.patchSettings({ revision: st.revision ?? "", voice_stt_online: true });
  };

  it("meeschrijven: met online aan geen tussenstukken; de hele opname gaat één keer, eerlijk teruggevallen in de diagnose", async () => {
    metrics.clearVoiceMetrics();
    const t = await setup(online);
    const calls: (boolean | undefined)[] = [];
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l, localOnly) => {
      calls.push(localOnly);
      return orig(a, l, localOnly);
    };
    fireEvent.pointerDown(t.ptt);
    await t.rail.findByText("Microfoon aan");
    const proc = t.procs.at(-1)!;
    const chunk = () => proc.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(4800).fill(0.2) } });
    // Zelfde opname als bij het meeschrijven hierboven: praten, pauze, weer praten.
    t.mic.level = 255;
    for (let i = 0; i < 18; i++) chunk();
    await new Promise((r) => setTimeout(r, 1800));
    t.mic.level = 0;
    for (let i = 0; i < 5; i++) chunk();
    await new Promise((r) => setTimeout(r, 600));
    expect(calls).toHaveLength(0);
    t.mic.level = 255;
    for (let i = 0; i < 10; i++) chunk();
    fireEvent.pointerUp(t.ptt);
    await waitFor(() => expect(t.asked).toHaveLength(1));
    expect(calls).toHaveLength(1);
    expect(calls[0]).not.toBe(true);
    expect(t.asked[0]).toBe("Hoe ging de verkoop deze week?");
    expect(metrics.voiceTurns().at(-1)?.stt).toMatch(/terugval: online herkenning \(OpenAI\) mislukte \(demo/);
    t.release();
  }, 20000);

  it("Hey ARIA: elk stukje uit de kamer wordt altijd lokaal gecontroleerd, ook met online aan", async () => {
    const t = await setup(online);
    const calls: (boolean | undefined)[] = [];
    const orig = t.backend.voiceTranscribeTimed.bind(t.backend);
    t.backend.voiceTranscribeTimed = async (a, l, localOnly) => {
      calls.push(localOnly);
      return orig(a, l, localOnly);
    };
    fireEvent.click(await t.rail.findByRole("button", { name: "Hey ARIA aanzetten" }));
    await t.rail.findByRole("button", { name: "Hey ARIA staat aan" });
    await waitFor(() => expect(t.procs.length).toBeGreaterThan(0));
    const proc = t.procs.at(-1)!;
    t.mic.level = 255;
    await new Promise((r) => setTimeout(r, 400));
    proc.onaudioprocess?.({ inputBuffer: { getChannelData: () => new Float32Array(48000).fill(0.2) } });
    t.mic.level = 0;
    await waitFor(() => expect(calls.length).toBeGreaterThan(0), { timeout: 3000 });
    expect(calls.every((c) => c === true)).toBe(true);
    expect((await t.backend.readLog(50)).some((e) => e.action === "Spraakherkenning online (OpenAI)")).toBe(false);
    fireEvent.click(t.rail.getByRole("button", { name: "Hey ARIA staat aan" }));
  }, 20000);
});

describe("ElevenLabs en stemprofielen (B177)", () => {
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
