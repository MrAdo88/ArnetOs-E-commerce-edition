// Lokale stemmen met een eigen motor (niet Piper of macOS): Supertonic 3 en VoXtream3 (B513).
export const isSupertonicVoice = (id: string) => id.startsWith("supertonic-");
export const isVoxtreamVoice = (id: string) => id.startsWith("voxtream3-");
/** Deze stemmen hebben de Piper-stemmotor niet nodig. */
export const hasOwnEngine = (id: string) => isSupertonicVoice(id) || isVoxtreamVoice(id);
/** Naam van de motor achter een lokale stem. */
export function localEngineName(id: string, ttsEngine: string): string {
  if (isSupertonicVoice(id)) return "Supertonic 3";
  if (isVoxtreamVoice(id)) return "VoXtream3";
  return ttsEngine === "macos" ? "macOS" : "Piper";
}
