/**
 * Welke spraakherkenning ARNET echt gebruikt (B356). De kern geeft bij elke herkenning model, motor en
 * een eventuele terugval terug (`voice_transcribe_timed`); de statusregel in het spraakpaneel toont dat,
 * in plaats van altijd "Whisper (lokaal)".
 */
import type { Settings, SpeechStatus, Transcript } from "./types";

export type SttUsed = Pick<Transcript, "model" | "engine" | "fallback">;

/** "Parakeet TDT v3" of "Whisper small". */
export function sttMotorName(used: Pick<Transcript, "model" | "engine">): string {
  if (used.engine === "sherpa-parakeet" || used.model === "parakeet") return "Parakeet TDT v3";
  if (used.engine === "demo") return `Whisper ${used.model} (demo)`;
  return `Whisper ${used.model === "turbo" ? "turbo" : used.model}`;
}

/** Zelfde keuze als de kern (`transcribe_auto` + `stt_plan`): wat ARNET bij de volgende vraag gebruikt. */
export function expectedStt(status: SpeechStatus, settings: Pick<Settings, "voice_stt_model" | "voice_stt_mode"> | null, lang: string): string {
  const installed = new Set(status.stt_models.filter((m) => m.installed).map((m) => m.id));
  const fixed = settings?.voice_stt_model ?? "";
  if (fixed === "parakeet" || (!fixed && installed.has("parakeet") && lang !== "ar")) return "Parakeet TDT v3";
  if (fixed && fixed !== "parakeet" && installed.has(fixed as "base")) return `Whisper ${fixed}`;
  const order = settings?.voice_stt_mode === "nauwkeurig" ? ["turbo", "small", "base"] : ["small", "base", "turbo"];
  const model = order.find((id) => installed.has(id as "base"));
  return model ? `Whisper ${model}` : "Whisper";
}

/** De statusregel "Spraak" in het spraakpaneel. */
export function sttStatusText(
  status: SpeechStatus | null,
  settings: Pick<Settings, "voice_stt_model" | "voice_stt_mode"> | null,
  lang: string,
  last: SttUsed | null,
): string {
  if (!status) return "controleren…";
  if (!status.stt_ready) return "nog in te stellen";
  if (!last) return `${expectedStt(status, settings, lang)} (lokaal)`;
  const used = `${sttMotorName(last)} (lokaal, laatst gebruikt)`;
  return last.fallback ? `${used} · ${last.fallback}` : used;
}
