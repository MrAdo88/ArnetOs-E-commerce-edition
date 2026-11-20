// Gestreamd geluid afspelen (B177, ElevenLabs): PCM 16 bit mono in stukjes, naadloos achter elkaar
// ingepland. Eerste geluid zodra het eerste stukje binnen is; stoppen gaat meteen.

import { bandLevels, smooth, SILENT, type Levels } from "./voice";
import { setViseme, visemeFromSpectrum } from "./viseme";

export interface PcmPlayer {
  /** Stukje PCM 16 bit little-endian (even aantal bytes). */
  push(bytes: Uint8Array): void;
  /** Er komt niets meer; `done` volgt zodra alles gespeeld is. */
  end(): void;
  stop(): void;
  /** Eerste stukje hoorbaar ingepland. */
  started: Promise<void>;
  done: Promise<void>;
}

/** PCM 16 bit (little-endian) naar getallen tussen -1 en 1. */
export function pcm16ToFloat(bytes: Uint8Array): Float32Array {
  const n = Math.floor(bytes.length / 2);
  const out = new Float32Array(n);
  const view = new DataView(bytes.buffer, bytes.byteOffset, n * 2);
  for (let i = 0; i < n; i++) out[i] = view.getInt16(i * 2, true) / 32768;
  return out;
}

export function createPcmPlayer(sampleRate: number, onLevels: (l: Levels) => void): PcmPlayer {
  const Ctx = (globalThis as unknown as { AudioContext: typeof AudioContext }).AudioContext;
  const ctx = new Ctx();
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 512;
  analyser.connect(ctx.destination);
  const sources = new Set<AudioBufferSourceNode>();
  let next = 0;
  let ended = false;
  let stopped = false;
  let resolveStarted: () => void = () => undefined;
  let resolveDone: () => void = () => undefined;
  const started = new Promise<void>((r) => (resolveStarted = r));
  const done = new Promise<void>((r) => (resolveDone = r));
  let raf = 0;
  const data = new Uint8Array(analyser.frequencyBinCount || 256);
  let cur: Levels = SILENT;
  const tick = () => {
    if (stopped) return;
    analyser.getByteFrequencyData?.(data);
    // Echte banden (laag/midden/hoog), net als bij Piper: de meter en de mondvorm volgen de klank.
    cur = smooth(cur, bandLevels(data, ctx.sampleRate || sampleRate, analyser.fftSize || 512));
    setViseme(visemeFromSpectrum(data, ctx.sampleRate || sampleRate, analyser.fftSize || 512, analyser.minDecibels ?? -100, analyser.maxDecibels ?? -30));
    onLevels(cur);
    raf = requestAnimationFrame(tick);
  };
  const finish = () => {
    if (stopped) return;
    stopped = true;
    cancelAnimationFrame(raf);
    setViseme(null);
    onLevels([0, 0, 0]);
    void ctx.close().catch(() => undefined);
    resolveStarted();
    resolveDone();
  };
  const maybeDone = () => {
    if (ended && sources.size === 0) finish();
  };
  return {
    push(bytes) {
      if (stopped || ended || bytes.length < 2) return;
      const samples = pcm16ToFloat(bytes);
      const buf = ctx.createBuffer(1, samples.length, sampleRate);
      buf.getChannelData(0).set(samples);
      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.connect(analyser);
      // Kleine voorsprong (40 ms) tegen haperen; daarna sluiten de stukjes precies op elkaar aan.
      const at = Math.max(ctx.currentTime + 0.04, next);
      next = at + samples.length / sampleRate;
      src.onended = () => {
        sources.delete(src);
        maybeDone();
      };
      sources.add(src);
      src.start(at);
      if (sources.size === 1 && !raf) {
        raf = requestAnimationFrame(tick);
        resolveStarted();
      }
    },
    end() {
      ended = true;
      maybeDone();
    },
    stop() {
      for (const s of sources) {
        try {
          s.stop();
        } catch {
          /* al gestopt */
        }
      }
      sources.clear();
      finish();
    },
    started,
    done,
  };
}
