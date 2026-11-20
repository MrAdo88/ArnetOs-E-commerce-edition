// Voorbeeld van ARIA 2.5D bij Instellingen → Weergave (B227): bekijk hoe ARIA op elke toestand
// reageert, met de gemeten beelden per seconde erbij. Dit is een voorbeeld: de knoppen bootsen een
// toestand na. In de rechterbalk volgt ARIA alleen wat er echt gebeurt.
import { useEffect, useRef, useState } from "react";
import type { AvatarActivity } from "../lib/avatarAnimator";
import type { AriaGesture } from "../lib/aria2d5/animationController";
import type { AriaExpression } from "../lib/aria2d5/facialExpressions";
import { visemeFromSpectrum, type Viseme } from "../lib/viseme";
import { Aria2D5View } from "./Aria2D5View";

interface Demo {
  id: string;
  label: string;
  status: AvatarActivity;
  gesture?: AriaGesture;
  expression?: AriaExpression;
}

const DEMOS: Demo[] = [
  { id: "rust", label: "Rust", status: "rust" },
  { id: "luistert", label: "Luistert", status: "luistert" },
  { id: "denkt", label: "Denkt na", status: "denkt" },
  { id: "bezig", label: "Voert taak uit (wijst)", status: "bezig" },
  { id: "voltooid", label: "Klaar", status: "voltooid" },
  { id: "wacht", label: "Wacht op jou", status: "wacht" },
  { id: "fout", label: "Let op", status: "fout" },
  { id: "zwaai", label: "Begroet", status: "rust", gesture: "zwaai" },
  { id: "verward", label: "Verward", status: "rust", expression: "verward" },
];

type AudioCtor = typeof AudioContext;
const audioCtor = (): AudioCtor | undefined =>
  typeof window === "undefined" ? undefined : window.AudioContext ?? (window as unknown as { webkitAudioContext?: AudioCtor }).webkitAudioContext;

/**
 * Een kort proefgeluid (klinkers en een sisklank) dat echt klinkt. De mond volgt de METING van dat
 * geluid, via dezelfde analyse als bij de stem van ARIA (viseme.ts); er wordt geen mondbeweging verzonnen.
 */
function playTestVoice(onEnd: () => void): { level: () => number | null; viseme: () => Viseme | null; stop: () => void } | null {
  const Ctor = audioCtor();
  if (!Ctor) return null;
  const ctx = new Ctor();
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 1024;
  analyser.smoothingTimeConstant = 0.5;
  const out = ctx.createGain();
  out.gain.value = 0.22;
  analyser.connect(out).connect(ctx.destination);
  const t0 = ctx.currentTime + 0.05;
  // Lettergrepen: [start, duur, eerste klankgebied (Hz), tweede klankgebied (Hz), sisklank]
  const syllables: [number, number, number, number, boolean][] = [
    [0, 0.28, 750, 1200, false], [0.34, 0.24, 350, 800, false], [0.66, 0.16, 0, 0, true], [0.86, 0.3, 450, 2100, false],
    [1.3, 0.26, 700, 1150, false], [1.62, 0.24, 320, 750, false], [1.94, 0.3, 480, 2000, false], [2.32, 0.34, 760, 1250, false],
  ];
  const noise = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 0.3), ctx.sampleRate);
  const data = noise.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
  let end = t0;
  for (const [at, length, f1, f2, hiss] of syllables) {
    const start = t0 + at;
    end = Math.max(end, start + length);
    const env = ctx.createGain();
    env.gain.setValueAtTime(0, start);
    env.gain.linearRampToValueAtTime(1, start + 0.04);
    env.gain.setValueAtTime(1, start + length - 0.06);
    env.gain.linearRampToValueAtTime(0, start + length);
    env.connect(analyser);
    if (hiss) {
      const src = ctx.createBufferSource();
      src.buffer = noise;
      const high = ctx.createBiquadFilter();
      high.type = "bandpass";
      high.frequency.value = 6000;
      high.Q.value = 1.2;
      src.connect(high).connect(env);
      src.start(start);
      src.stop(start + length);
    } else {
      const osc = ctx.createOscillator();
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(190, start);
      osc.frequency.linearRampToValueAtTime(170, start + length);
      for (const f of [f1, f2]) {
        const band = ctx.createBiquadFilter();
        band.type = "bandpass";
        band.frequency.value = f;
        band.Q.value = 6;
        osc.connect(band).connect(env);
      }
      osc.start(start);
      osc.stop(start + length);
    }
  }
  const wave = new Uint8Array(analyser.fftSize);
  const spectrum = new Uint8Array(analyser.frequencyBinCount);
  let closed = false;
  const stop = () => {
    if (closed) return;
    closed = true;
    void ctx.close().catch(() => undefined);
    onEnd();
  };
  const timer = window.setTimeout(stop, (end - ctx.currentTime + 0.25) * 1000);
  return {
    level() {
      if (closed) return null;
      analyser.getByteTimeDomainData(wave);
      let sum = 0;
      for (let i = 0; i < wave.length; i++) sum += ((wave[i] - 128) / 128) ** 2;
      return Math.min(1, Math.sqrt(sum / wave.length) * 3.2);
    },
    viseme() {
      if (closed) return null;
      analyser.getByteFrequencyData(spectrum);
      return visemeFromSpectrum(spectrum, ctx.sampleRate, analyser.fftSize);
    },
    stop() {
      window.clearTimeout(timer);
      stop();
    },
  };
}

export function Aria2D5Preview({ name = "ARIA", animated = true }: { name?: string; animated?: boolean }) {
  const [demo, setDemo] = useState<Demo>(DEMOS[0]);
  const [speaking, setSpeaking] = useState(false);
  const voice = useRef<ReturnType<typeof playTestVoice>>(null);
  useEffect(() => () => voice.current?.stop(), []);
  const canSpeak = Boolean(audioCtor());

  const speak = () => {
    voice.current?.stop();
    const started = playTestVoice(() => {
      voice.current = null;
      setSpeaking(false);
    });
    voice.current = started;
    setSpeaking(Boolean(started));
  };
  const choose = (d: Demo) => {
    voice.current?.stop();
    setDemo(d);
  };

  return (
    <div className="aria-2d5-preview" aria-label={`Voorbeeld van ${name} in 2.5D`}>
      <Aria2D5View
        status={speaking ? "spreekt" : demo.status}
        gesture={speaking ? null : demo.gesture ?? null}
        expression={speaking ? null : demo.expression ?? null}
        animated={animated}
        audioLevel={() => voice.current?.level() ?? null}
        audioViseme={() => voice.current?.viseme() ?? null}
        width={380}
        meter
        name={name}
      />
      <div className="aria-2d5-preview-side">
        <b>{name} · 2.5D-voorbeeld</b>
        <p className="small-text muted">
          De kamer staat vast; alleen {name} beweegt. De knoppen laten zien hoe {name} reageert. In de rechterbalk volgt {name} alleen wat er echt gebeurt.
        </p>
        <div className="aria-2d5-preview-btns" role="group" aria-label={`Bekijk hoe ${name} reageert`}>
          {DEMOS.map((d) => (
            <button key={d.id} type="button" className={"btn small " + (!speaking && demo.id === d.id ? "primary" : "ghost")} aria-pressed={!speaking && demo.id === d.id} onClick={() => choose(d)}>
              {d.label}
            </button>
          ))}
          {canSpeak && (
            <button type="button" className={"btn small " + (speaking ? "primary" : "ghost")} aria-pressed={speaking} onClick={speak}>
              Spreekt (proefgeluid)
            </button>
          )}
        </div>
        <p className="small-text muted">
          Bij "Spreekt" hoor je een kort proefgeluid; de mond volgt de meting van dat geluid. Bij een echt antwoord volgt de mond de stem van {name}. Het cijfer linksboven is op deze computer gemeten.
        </p>
      </div>
    </div>
  );
}
