import { afterEach, describe, expect, it, vi } from "vitest";
import { MicError, playWav, startRecording } from "./voice";

afterEach(() => vi.unstubAllGlobals());

describe("voice: audio resources on startup failures", () => {
  it("releases an acquired microphone when AudioContext is unavailable", async () => {
    const stop = vi.fn();
    vi.stubGlobal("navigator", {
      mediaDevices: { getUserMedia: vi.fn().mockResolvedValue({ getTracks: () => [{ stop }] }) },
    });
    vi.stubGlobal("AudioContext", undefined);

    await expect(startRecording(() => undefined, "")).rejects.toBeInstanceOf(MicError);
    expect(stop).toHaveBeenCalledOnce();
  });

  it("releases microphone and audio context when a suspended context cannot resume", async () => {
    const stop = vi.fn();
    const close = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", {
      mediaDevices: { getUserMedia: vi.fn().mockResolvedValue({ getTracks: () => [{ stop }] }) },
    });
    class BlockedAudioContext {
      state = "suspended";
      resume = vi.fn().mockRejectedValue(new Error("audio blocked"));
      close = close;
    }
    vi.stubGlobal("AudioContext", BlockedAudioContext);

    await expect(startRecording(() => undefined, "")).rejects.toThrow("Geluid kan niet worden gestart");
    expect(stop).toHaveBeenCalledOnce();
    expect(close).toHaveBeenCalledOnce();
  });

  it("closes audio context when playback WAV decoding fails", async () => {
    const close = vi.fn().mockResolvedValue(undefined);
    class InvalidWavContext {
      state = "running";
      decodeAudioData = vi.fn().mockRejectedValue(new Error("invalid WAV"));
      close = close;
    }
    vi.stubGlobal("AudioContext", InvalidWavContext);

    await expect(playWav(new Uint8Array([0, 1]), () => undefined)).rejects.toThrow("invalid WAV");
    expect(close).toHaveBeenCalledOnce();
  });

  it("closes audio context when playback cannot resume", async () => {
    const close = vi.fn().mockResolvedValue(undefined);
    const decodeAudioData = vi.fn();
    class BlockedPlaybackContext {
      state = "suspended";
      resume = vi.fn().mockRejectedValue(new Error("audio blocked"));
      decodeAudioData = decodeAudioData;
      close = close;
    }
    vi.stubGlobal("AudioContext", BlockedPlaybackContext);

    await expect(playWav(new Uint8Array([0, 1]), () => undefined)).rejects.toThrow("audio blocked");
    expect(decodeAudioData).not.toHaveBeenCalled();
    expect(close).toHaveBeenCalledOnce();
  });
  it("releases the microphone on audio graph setup errors", async () => {
    for (const step of ["source", "analyser", "processor"] as const) {
      const stop = vi.fn();
      const close = vi.fn().mockResolvedValue(undefined);
      vi.stubGlobal("navigator", {
        mediaDevices: { getUserMedia: vi.fn().mockResolvedValue({ getTracks: () => [{ stop }] }) },
      });
      class FaultyAudioContext {
        state = "running";
        close = close;
        createMediaStreamSource() {
          if (step === "source") throw new Error("audio graph failed");
          return { connect: vi.fn() };
        }
        createAnalyser() {
          if (step === "analyser") throw new Error("audio graph failed");
          return { fftSize: 512, smoothingTimeConstant: 0.5 };
        }
        createScriptProcessor() {
          throw new Error("audio graph failed");
        }
      }
      vi.stubGlobal("AudioContext", FaultyAudioContext);
      await expect(startRecording(() => undefined, "")).rejects.toThrow("Geluid kan niet worden gestart");
      expect(stop).toHaveBeenCalledOnce();
      expect(close).toHaveBeenCalledOnce();
    }
  });

});

describe("withTimeout: een stap van de stem blijft nooit eindeloos hangen", () => {
  it("geeft het antwoord door als het op tijd komt, en een fout als de stap zelf faalt", async () => {
    const { withTimeout } = await import("./voice");
    await expect(withTimeout(Promise.resolve(7), 1000, "te laat")).resolves.toBe(7);
    await expect(withTimeout(Promise.reject(new Error("kapot")), 1000, "te laat")).rejects.toThrow("kapot");
  });
  it("stopt met wachten na de limiet en ruimt op", async () => {
    const { withTimeout } = await import("./voice");
    let cleaned = false;
    const never = new Promise<number>(() => undefined);
    await expect(withTimeout(never, 20, "bleef hangen", () => { cleaned = true; })).rejects.toThrow("bleef hangen");
    expect(cleaned).toBe(true);
  });
});

describe("gedeeld geluidskanaal: een lang gesprek opent niet steeds nieuwe kanalen", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("twintig zinnen afspelen gebruikt één kanaal en sluit het niet", async () => {
    let made = 0;
    const close = vi.fn().mockResolvedValue(undefined);
    class Ctx {
      state = "running";
      sampleRate = 48000;
      destination = {};
      close = close;
      constructor() {
        made++;
      }
      resume = vi.fn().mockResolvedValue(undefined);
      decodeAudioData = vi.fn().mockResolvedValue({});
      createAnalyser = () => ({ fftSize: 0, smoothingTimeConstant: 0, frequencyBinCount: 8, connect: vi.fn(), disconnect: vi.fn(), getByteFrequencyData: vi.fn() });
      createBufferSource = () => {
        const src: { buffer: unknown; onended: (() => void) | null; connect: () => void; disconnect: () => void; start: () => void; stop: () => void } = {
          buffer: null,
          onended: null,
          connect: vi.fn(),
          disconnect: vi.fn(),
          start: () => setTimeout(() => src.onended?.(), 0),
          stop: vi.fn(),
        };
        return src;
      };
    }
    vi.stubGlobal("AudioContext", Ctx);
    for (let i = 0; i < 20; i++) {
      const p = await playWav(new Uint8Array([0, 1]), () => undefined);
      await p.done;
    }
    expect(made).toBe(1);
    expect(close).not.toHaveBeenCalled();
  });

  it("een kanaal dat niet wil starten houdt ARIA niet eindeloos vast en wordt weggegooid", async () => {
    vi.useFakeTimers();
    const close = vi.fn().mockResolvedValue(undefined);
    class Stuck {
      state = "suspended";
      close = close;
      resume = () => new Promise<void>(() => undefined);
    }
    vi.stubGlobal("AudioContext", Stuck);
    // Vers geladen: het gedeelde kanaal van de vorige test telt hier niet mee.
    vi.resetModules();
    const fresh = await import("./voice");
    const attempt = fresh.playWav(new Uint8Array([0, 1]), () => undefined);
    const outcome = expect(attempt).rejects.toThrow("Geluid kan niet worden gestart");
    await vi.advanceTimersByTimeAsync(9000);
    await outcome;
    expect(close).toHaveBeenCalledOnce();
    vi.useRealTimers();
  });
});
