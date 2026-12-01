/**
 * Welke spraakherkenning ARNET echt gebruikt (B362). De kern geeft bij elke herkenning model, motor en
 * een eventuele terugval terug (`voice_transcribe_timed`); de statusregel in het spraakpaneel toont dat,
 * in plaats van altijd "Whisper (lokaal)".
 */
import type { Settings, SpeechStatus, Transcript, Weergave } from "./types";

export type SttUsed = Pick<Transcript, "model" | "engine" | "fallback" | "vad" | "online">;

/**
 * Taal voor de spraakherkenning, zoals de kern (`Weergave::stt_lang`, B239): de eigen keuze, anders de
 * gesprekstaal, anders Nederlands. Zo kiest ook "auto" bij Arabisch Whisper (Parakeet kent geen Arabisch).
 */
export function sttLang(w: Pick<Weergave, "voice_lang" | "chat_language" | "ui_language">): "nl" | "en" | "ar" {
  const ok = (l: string): l is "nl" | "en" | "ar" => ["nl", "en", "ar"].includes(l);
  const chat = w.chat_language || w.ui_language;
  return ok(w.voice_lang) ? w.voice_lang : ok(chat) ? chat : "nl";
}

/**
 * Tussenstukken herkennen terwijl je praat (meeschrijven, B183)? Niet bij "nauwkeurig" (één keer het geheel),
 * en niet met online herkenning (B388): dan gaat alleen de hele opname één keer naar OpenAI, in plaats van elk
 * stuk apart (en bij een fout nog eens het geheel: dubbel betaald en dubbel wachten).
 */
export function liveSttPieces(settings: Pick<Settings, "voice_stt_mode" | "voice_stt_online"> | null): boolean {
  return settings?.voice_stt_mode !== "nauwkeurig" && !settings?.voice_stt_online;
}

/** "Parakeet TDT v3" of "Whisper small". */
export function sttMotorName(used: Pick<Transcript, "model" | "engine">): string {
  if (used.engine === "openai") return `OpenAI ${used.model}`;
  if (used.engine === "sherpa-parakeet" || used.model === "parakeet") return "Parakeet TDT v3";
  if (used.engine === "demo") return `Whisper ${used.model} (demo)`;
  return `Whisper ${used.model === "turbo" ? "turbo" : used.model}`;
}

/** Zelfde keuze als de kern (`transcribe_auto` + `stt_plan`): wat ARNET bij de volgende vraag gebruikt. */
export function expectedStt(status: SpeechStatus, settings: Pick<Settings, "voice_stt_model" | "voice_stt_mode" | "voice_stt_online"> | null, lang: string): string {
  const local = expectedLocalStt(status, settings, lang);
  // B388: online (OpenAI) eerst als de gebruiker dat aanzette; lukt het niet, dan deze lokale motor.
  return settings?.voice_stt_online ? `OpenAI (online), anders ${local} (lokaal)` : local;
}

function expectedLocalStt(status: SpeechStatus, settings: Pick<Settings, "voice_stt_model" | "voice_stt_mode" | "voice_stt_online"> | null, lang: string): string {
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
  settings: Pick<Settings, "voice_stt_model" | "voice_stt_mode" | "voice_stt_online"> | null,
  lang: string,
  last: SttUsed | null,
): string {
  if (!status) return "controleren…";
  if (!status.stt_ready) return "nog in te stellen";
  if (!last) return settings?.voice_stt_online ? expectedStt(status, settings, lang) : `${expectedStt(status, settings, lang)} (lokaal)`;
  const used = `${sttMotorName(last)} (${last.engine === "openai" ? "online" : "lokaal"}, laatst gebruikt)`;
  return last.fallback ? `${used} · ${last.fallback}` : used;
}
