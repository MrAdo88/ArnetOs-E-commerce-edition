/**
 * Spraak in de app (B83): opnemen zolang de knop is ingedrukt en een antwoord afspelen. De
 * KITT-meter krijgt alleen de echte geluidssterkte (microfoon of stem) via een AnalyserNode; zonder
 * geluid staat hij op nul. Alles blijft in het geheugen; er wordt niets bewaard.
 */
import { setViseme, visemeFromSpectrum } from "./viseme";

export type Levels = [number, number, number];
export const SILENT: Levels = [0, 0, 0];

export type MicProblem = "geen_toestemming" | "geen_microfoon";
export class MicError extends Error {
  constructor(public kind: MicProblem, message: string) {
    super(message);
  }
}

/** Grenzen van de drie kolommen in Hz: laag (grondtoon), midden (klinkers), hoog (medeklinkers). */
const BANDS: [number, number][] = [
  [80, 400],
  [400, 2000],
  [2000, 6000],
];

/** Drie niveaus 0–1 uit de frequentiegegevens van een AnalyserNode (bytes 0–255 per frequentieband). */
export function bandLevels(data: ArrayLike<number>, sampleRate: number, fftSize: number): Levels {
  const hzPerBin = sampleRate / fftSize;
  return BANDS.map(([lo, hi]) => {
    const from = Math.max(1, Math.floor(lo / hzPerBin));
    const to = Math.min(data.length - 1, Math.ceil(hi / hzPerBin));
    if (to < from) return 0;
    let sum = 0;
    for (let i = from; i <= to; i++) sum += data[i];
    const avg = sum / (to - from + 1) / 255;
    // Zachte ondergrens tegen ruis; daarboven iets versterkt zodat spraak de kolom goed vult.
    return Math.max(0, Math.min(1, (avg - 0.08) * 1.8));
  }) as Levels;
}

/** Snel omhoog, rustig omlaag (zoals een echte VU-meter). */
export function smooth(prev: Levels, next: Levels, attack = 0.6, release = 0.18): Levels {
  return prev.map((p, i) => {
    const n = next[i];
    return p + (n - p) * (n > p ? attack : release);
  }) as Levels;
}

/**
 * Omzetten naar 16 kHz met een laagdoorlaatfilter ervoor (B362). Alleen middelen (zoals vóór B362) liet
 * tonen boven 8 kHz (sisklanken, ruis van ventilatoren) als vervormde lagere tonen terugkomen
 * ("aliasing"). Nu: per uitvoersample een gewogen som van de omliggende invoer (windowed sinc, Blackman,
 * kantelpunt 7,2 kHz). Gemeten in de Vitest-test: 1–5 kHz blijft gelijk (±3 %), 9 kHz en hoger minstens
 * 40 dB zachter.
 */
export function resampleTo16k(all: Float32Array, inRate: number): Float32Array {
  const gcd = (a: number, b: number): number => (b === 0 ? a : gcd(b, a % b));
  const rate = Math.round(inRate);
  const g = gcd(rate, 16000);
  // Uitvoersample i ligt op invoerpositie i·M/L; na L uitvoersamples herhaalt het patroon zich.
  const L = 16000 / g;
  const M = rate / g;
  const out = new Float32Array(Math.floor((all.length * L) / M));
  // Kantelpunt in cycli per invoersample: 7,2 kHz, of lager als de invoer zelf minder dan 16 kHz is.
  const fc = (Math.min(rate, 16000) * 0.45) / rate;
  const half = Math.ceil(6 / fc); // 12 nuldoorgangen van de sinc aan elke kant van het midden
  const taps = 2 * half + 1;
  // Filtergewichten vooraf, één rij per fase (bij 48 kHz maar één, bij 44,1 kHz 160): zo blijft een
  // opname van 2 minuten snel (zie de test).
  const bank = new Float32Array(L * taps);
  for (let ph = 0; ph < L; ph++) {
    const frac = ph / L;
    let sum = 0;
    for (let k = 0; k < taps; k++) {
      const x = k - half - frac;
      const sinc = x === 0 ? 1 : Math.sin(2 * Math.PI * fc * x) / (2 * Math.PI * fc * x);
      const ax = Math.abs(x);
      const w = ax >= half ? 0 : 0.42 + 0.5 * Math.cos((Math.PI * x) / half) + 0.08 * Math.cos((2 * Math.PI * x) / half);
      bank[ph * taps + k] = sinc * w;
      sum += sinc * w;
    }
    // Som 1: een constante blijft precies gelijk.
    for (let k = 0; k < taps; k++) bank[ph * taps + k] /= sum;
  }
  const n = all.length;
  for (let i = 0; i < out.length; i++) {
    const pos = i * M;
    const j0 = Math.floor(pos / L);
    const row = (pos - j0 * L) * taps;
    const from = j0 - half;
    let acc = 0;
    if (from >= 0 && from + taps <= n) {
      for (let k = 0; k < taps; k++) acc += all[from + k] * bank[row + k];
    } else {
      // Aan de randen: alleen de bestaande samples, opnieuw genormaliseerd.
      let weight = 0;
      for (let k = 0; k < taps; k++) {
        const j = from + k;
        if (j < 0 || j >= n) continue;
        acc += all[j] * bank[row + k];
        weight += bank[row + k];
      }
      acc = weight !== 0 ? acc / weight : 0;
    }
    out[i] = acc;
  }
  return out;
}

/** Opname (Float32, elke frequentie) → WAV 16 kHz, mono, 16 bit, zoals whisper.cpp hem wil. */
export function encodeWav16k(chunks: Float32Array[], inRate: number): Uint8Array {
  const total = chunks.reduce((n, c) => n + c.length, 0);
  // Samples achter elkaar zetten over de losse stukken heen.
  const all = new Float32Array(total);
  let pos = 0;
  for (const c of chunks) {
    all.set(c, pos);
    pos += c.length;
  }
  const samples = inRate === 16000 ? all : resampleTo16k(all, inRate);
  const out = samples.length;
  const buf = new Uint8Array(44 + out * 2);
  const dv = new DataView(buf.buffer);
  const text = (o: number, t: string) => [...t].forEach((c, i) => dv.setUint8(o + i, c.charCodeAt(0)));
  text(0, "RIFF");
  dv.setUint32(4, 36 + out * 2, true);
  text(8, "WAVEfmt ");
  dv.setUint32(16, 16, true);
  dv.setUint16(20, 1, true);
  dv.setUint16(22, 1, true);
  dv.setUint32(24, 16000, true);
  dv.setUint32(28, 32000, true);
  dv.setUint16(32, 2, true);
  dv.setUint16(34, 16, true);
  text(36, "data");
  dv.setUint32(40, out * 2, true);
  for (let i = 0; i < out; i++) {
    const v = Math.max(-1, Math.min(1, samples[i]));
    dv.setInt16(44 + i * 2, Math.round(v * 32767), true);
  }
  return buf;
}

export function toBase64(bytes: Uint8Array): string {
  let bin = "";
  for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(bin);
}
export function fromBase64(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

type Ctx = typeof AudioContext;
function audioContext(): AudioContext {
  const C: Ctx | undefined = window.AudioContext ?? (window as unknown as { webkitAudioContext?: Ctx }).webkitAudioContext;
  if (!C) throw new MicError("geen_microfoon", "Geluid wordt op dit systeem niet ondersteund");
  return new C();
}

/**
 * Eén gedeeld geluidskanaal voor afspelen en één voor de microfoon, voor de hele looptijd van de app.
 *
 * Eerder kreeg elke gesproken zin en elke keer luisteren een eigen kanaal dat daarna weer werd gesloten: in
 * een lang gesprek honderden keren. Webweergaven staan maar een handvol kanalen toe en sluiten ze traag;
 * na een lang gesprek kon een nieuw kanaal niet meer starten en bleef ARIA eindeloos wachten (founder,
 * 22-11: "het blijft vastlopen na grote gesprekken"). Nu wordt het kanaal hergebruikt en heeft het starten
 * een tijdslimiet; lukt het niet, dan wordt het kanaal weggegooid zodat de volgende poging schoon begint.
 */
const shared: { play: AudioContext | null; mic: AudioContext | null } = { play: null, mic: null };
/** Langste tijd (ms) om een geluidskanaal te starten. */
const CONTEXT_START_MS = 8000;

function dropContext(kind: "play" | "mic") {
  const ctx = shared[kind];
  shared[kind] = null;
  if (ctx) void ctx.close().catch(() => undefined);
}

/** Sluit beide gedeelde kanalen (bij afsluiten, en in tests die elk een eigen nagebootste geluidskaart gebruiken). */
export function closeAudio() {
  dropContext("play");
  dropContext("mic");
}

async function sharedContext(kind: "play" | "mic"): Promise<AudioContext> {
  let ctx = shared[kind];
  if (!ctx || ctx.state === "closed") {
    ctx = audioContext();
    shared[kind] = ctx;
  }
  // "suspended" (nog niet gestart) of "interrupted" (door het systeem onderbroken, WebKit): opnieuw starten.
  if (ctx.state !== "running") {
    try {
      await withTimeout(ctx.resume(), CONTEXT_START_MS, "Geluid kan niet worden gestart");
    } catch (e) {
      dropContext(kind);
      throw e;
    }
  }
  return ctx;
}

/** Meter laten meelopen met een AnalyserNode zolang `active()` waar is; stopt vanzelf als het venster verborgen is (requestAnimationFrame). */
function meter(analyser: AnalyserNode, rate: number, onLevels: (l: Levels) => void, speech = false) {
  const data = new Uint8Array(analyser.frequencyBinCount);
  let cur: Levels = SILENT;
  let raf = 0;
  const tick = () => {
    analyser.getByteFrequencyData(data);
    cur = smooth(cur, bandLevels(data, rate, analyser.fftSize));
    // Afspelen van de stem: ook de mondvorm voor de avatar (B183).
    if (speech) setViseme(visemeFromSpectrum(data, rate, analyser.fftSize, analyser.minDecibels ?? -100, analyser.maxDecibels ?? -30));
    onLevels(cur);
    raf = requestAnimationFrame(tick);
  };
  raf = requestAnimationFrame(tick);
  return () => {
    cancelAnimationFrame(raf);
    if (speech) setViseme(null);
    onLevels(SILENT);
  };
}

export interface Recording {
  /** Opname stoppen en als WAV (16 kHz mono) teruggeven. */
  stop(): Uint8Array;
  /** Opname weggooien. */
  cancel(): void;
  seconds(): number;
  /** Hardste geluid tot nu toe, 0–1. */
  peak(): number;
  /** Naam van de microfoon die echt wordt gebruikt (leeg als het systeem die niet geeft). */
  label(): string;
  /** Alleen de laatste `keepSeconds` bewaren (B183: tijdens meeluisteren niets onnodig vasthouden). */
  trim(keepSeconds: number): void;
  /** Stuk van de opname (seconden vanaf het begin) als WAV, zonder te stoppen (B183). */
  slice(fromSec: number, toSec?: number): Uint8Array;
  /**
   * Of de webweergave meldt dat haar echo-onderdrukking aan staat (B377, `getSettings().echoCancellation`):
   * `null` = de webweergave zegt het niet. Een melding is geen meting: het zegt alleen dat ze het probeert.
   */
  echoCancellation(): boolean | null;
}

export interface RecordOptions {
  /**
   * Echo-onderdrukking van het systeem (B183). Nodig als er tegelijk iets afspeelt (onderbreken met je
   * stem); bij de knop staat hij uit, omdat hij sommige Windows-microfoons bijna stil maakt.
   */
  echoCancellation?: boolean;
}

/** Stuk uit opgenomen blokken (samples vanaf het begin). */
export function sliceChunks(chunks: Float32Array[], from: number, to: number): Float32Array[] {
  const out: Float32Array[] = [];
  let pos = 0;
  for (const c of chunks) {
    const end = pos + c.length;
    if (end > from && pos < to) out.push(c.subarray(Math.max(0, from - pos), Math.min(c.length, to - pos)));
    pos = end;
    if (pos >= to) break;
  }
  return out;
}

/** Onder deze piek (zelfde grens als de kern, spraak.rs SILENT_PEAK = 400 van 32767) is er niets gezegd. */
export const QUIET_PEAK = 400 / 32767;

const MIC_KEY = "arnet.microfoon";
/** Gekozen microfoon op deze computer (apparaat-ID's gelden per computer, dus lokaal bewaard). */
export function micChoice(): string {
  try {
    return localStorage.getItem(MIC_KEY) ?? "";
  } catch {
    return "";
  }
}
export function setMicChoice(id: string) {
  try {
    if (id) localStorage.setItem(MIC_KEY, id);
    else localStorage.removeItem(MIC_KEY);
  } catch {
    /* geen opslag: dan de standaardmicrofoon */
  }
}

export interface Microphone {
  id: string;
  label: string;
}
/** Microfoons op deze computer. Namen zijn er pas nadat de microfoon één keer is toegestaan. */
export async function listMicrophones(): Promise<Microphone[]> {
  if (!navigator.mediaDevices?.enumerateDevices) return [];
  try {
    const all = await navigator.mediaDevices.enumerateDevices();
    return all
      .filter((d) => d.kind === "audioinput" && d.deviceId && d.deviceId !== "default" && d.deviceId !== "communications")
      .map((d, i) => ({ id: d.deviceId, label: d.label || `Microfoon ${i + 1}` }));
  } catch {
    return [];
  }
}

/** Waar de gebruiker het volume en de toegang van de microfoon regelt, per systeem. */
export function micHelp(): string {
  const ua = typeof navigator !== "undefined" ? navigator.userAgent : "";
  if (/Windows/i.test(ua))
    return "Op Windows: Instellingen → Privacy en beveiliging → Microfoon → zet \"Bureaublad-apps toegang geven tot je microfoon\" aan, en zet bij Systeem → Geluid → Invoer het volume omhoog.";
  if (/Mac OS X|Macintosh/i.test(ua)) return "Op de Mac: Systeeminstellingen → Privacy en beveiliging → Microfoon → zet ARNET aan, en kijk bij Geluid → Invoer of het niveau beweegt.";
  return "Kijk in de geluidsinstellingen van je computer of de juiste invoer is gekozen en niet gedempt is.";
}

/** Microfoon aan en opnemen. Geeft een duidelijke fout als er geen toestemming of microfoon is. */
export async function startRecording(onLevels: (l: Levels) => void, deviceId: string = micChoice(), opts: RecordOptions = {}): Promise<Recording> {
  if (!navigator.mediaDevices?.getUserMedia) throw new MicError("geen_microfoon", "Geen microfoon gevonden");
  // Spraak met de knop ingedrukt: er speelt dan niets af, dus geen echo-onderdrukking (die maakt
  // sommige Windows-microfoons bijna stil). Automatische versterking helpt een zachte microfoon.
  const audio = (id?: string): MediaTrackConstraints => ({
    ...(id ? { deviceId: { exact: id } } : {}),
    channelCount: 1,
    echoCancellation: !!opts.echoCancellation,
    noiseSuppression: true,
    autoGainControl: true,
  });
  let stream: MediaStream;
  try {
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: audio(deviceId || undefined) });
    } catch (e) {
      // Gekozen microfoon niet (meer) aangesloten: dan de standaardmicrofoon.
      const name = (e as { name?: string })?.name ?? "";
      if (!deviceId || (name !== "OverconstrainedError" && name !== "NotFoundError")) throw e;
      stream = await navigator.mediaDevices.getUserMedia({ audio: audio() });
    }
  } catch (e) {
    const name = (e as { name?: string })?.name ?? "";
    if (name === "NotAllowedError" || name === "SecurityError") throw new MicError("geen_toestemming", "Geen toestemming voor de microfoon");
    throw new MicError("geen_microfoon", "Geen microfoon gevonden");
  }
  let ctx: AudioContext;
  try {
    // Als de webweergave de audio niet kan starten, mag de microfoon niet open blijven.
    // Een mislukte resume mag ook niet als stille, geslaagde opname worden behandeld.
    ctx = await sharedContext("mic");
  } catch (e) {
    stream.getTracks().forEach((t) => t.stop());
    if (e instanceof MicError) throw e;
    throw new MicError("geen_microfoon", "Geluid kan niet worden gestart");
  }
  try {
    const source = ctx.createMediaStreamSource(stream);
    const analyser = ctx.createAnalyser();
    analyser.fftSize = 512;
    analyser.smoothingTimeConstant = 0.5;
    source.connect(analyser);
    let chunks: Float32Array[] = [];
    // Weggeknipt begin (samples), zodat tijden in slice() vanaf het echte begin blijven tellen.
    let dropped = 0;
    // ScriptProcessor werkt in alle drie de webweergaven (WebView2, WebKit, WebKitGTK).
    const proc = ctx.createScriptProcessor(4096, 1, 1);
    let peak = 0;
    proc.onaudioprocess = (ev) => {
      const c = new Float32Array(ev.inputBuffer.getChannelData(0));
      for (let i = 0; i < c.length; i++) {
        const v = Math.abs(c[i]);
        if (v > peak) peak = v;
      }
      chunks.push(c);
    };
    source.connect(proc);
    proc.connect(ctx.destination); // nodig om te blijven lopen; de uitvoer is stil
    const stopMeter = meter(analyser, ctx.sampleRate, onLevels);
    const rate = ctx.sampleRate;
    let closed = false;
    const close = () => {
      if (closed) return;
      closed = true;
      stopMeter();
      proc.onaudioprocess = null;
      stream.getTracks().forEach((t) => t.stop());
      // Het kanaal blijft bestaan (gedeeld); alleen deze opname wordt losgekoppeld.
      for (const node of [source, analyser, proc]) {
        try {
          node.disconnect();
        } catch {
          /* al los */
        }
      }
    };
    return {
      stop() {
        close();
        return encodeWav16k(chunks, rate);
      },
      cancel: close,
      seconds: () => (dropped + chunks.reduce((n, c) => n + c.length, 0)) / rate,
      peak: () => peak,
      label: () => stream.getAudioTracks?.()[0]?.label ?? "",
      echoCancellation() {
        try {
          const v = stream.getAudioTracks?.()[0]?.getSettings?.().echoCancellation;
          return typeof v === "boolean" ? v : null;
        } catch {
          return null;
        }
      },
      trim(keepSeconds) {
        const keep = Math.max(0, Math.round(keepSeconds * rate));
        let total = chunks.reduce((n, c) => n + c.length, 0);
        while (chunks.length > 1 && total - chunks[0].length >= keep) {
          total -= chunks[0].length;
          dropped += chunks[0].length;
          chunks = chunks.slice(1);
        }
        // Na het knippen telt alleen nog de piek van wat er over is (echo van ARIA telt niet mee).
        peak = 0;
        for (const c of chunks) for (let i = 0; i < c.length; i++) peak = Math.max(peak, Math.abs(c[i]));
      },
      slice(fromSec, toSec) {
        const from = Math.max(0, Math.round(fromSec * rate) - dropped);
        const to = toSec === undefined ? Number.MAX_SAFE_INTEGER : Math.max(from, Math.round(toSec * rate) - dropped);
        return encodeWav16k(sliceChunks(chunks, from, to), rate);
      },
    };
  } catch (e) {
    // Fout tijdens het opbouwen van de audiografiek: geef de microfoon altijd vrij.
    stream.getTracks().forEach((t) => t.stop());
    dropContext("mic");
    if (e instanceof MicError) throw e;
    throw new MicError("geen_microfoon", "Geluid kan niet worden gestart");
  }
}

export interface Playback {
  stop(): void;
  done: Promise<void>;
}

/** WAV-geluid afspelen, met de meter op de echte uitvoer. */
export async function playWav(bytes: Uint8Array, onLevels: (l: Levels) => void): Promise<Playback> {
  const ctx = await sharedContext("play");
  let buffer: AudioBuffer;
  try {
    buffer = await withTimeout(ctx.decodeAudioData(bytes.slice().buffer), CONTEXT_START_MS, "Het geluid van de stem kan niet worden gelezen");
  } catch (e) {
    // Ongeldige WAV of geblokkeerde audio: het kanaal weggooien, de volgende zin begint schoon.
    dropContext("play");
    throw e;
  }
  const src = ctx.createBufferSource();
  src.buffer = buffer;
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 512;
  analyser.smoothingTimeConstant = 0.5;
  src.connect(analyser);
  analyser.connect(ctx.destination);
  const stopMeter = meter(analyser, ctx.sampleRate, onLevels, true);
  let finish: () => void = () => undefined;
  const done = new Promise<void>((r) => (finish = r));
  let closed = false;
  const close = () => {
    if (closed) return;
    closed = true;
    stopMeter();
    // Het kanaal blijft bestaan (gedeeld); alleen deze zin wordt losgekoppeld.
    for (const node of [src, analyser]) {
      try {
        node.disconnect();
      } catch {
        /* al los */
      }
    }
    finish();
  };
  src.onended = close;
  src.start();
  return {
    stop() {
      try {
        src.stop();
      } catch {
        /* al gestopt */
      }
      close();
    },
    done,
  };
}

/**
 * Wacht hooguit `ms` op `work`. Duurt het langer, dan stopt het wachten met een fout (en `onTimeout`
 * ruimt op). Voor stappen van de stem die nooit eindeloos mogen blijven hangen: bleef het maken of
 * afspelen van één zin hangen, dan bleef ARIA "praten" en deed de microfoon niets meer (22-11).
 */
export function withTimeout<T>(work: Promise<T>, ms: number, message: string, onTimeout?: () => void): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const id = setTimeout(() => {
      onTimeout?.();
      reject(new Error(message));
    }, ms);
    work.then(
      (v) => {
        clearTimeout(id);
        resolve(v);
      },
      (e) => {
        clearTimeout(id);
        reject(e);
      },
    );
  });
}
