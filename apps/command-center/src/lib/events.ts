/** Meldingen binnen de interface, zodat vaste onderdelen (statusbalk, ARIA-paneel) meteen bijwerken. */

/** Een sleutel is opgeslagen of verwijderd: de AI-status moet opnieuw worden gelezen. */
export const SECRETS_CHANGED = "arnet:sleutels-gewijzigd";

export function announceSecretsChanged(): void {
  if (typeof window !== "undefined") window.dispatchEvent(new Event(SECRETS_CHANGED));
}
