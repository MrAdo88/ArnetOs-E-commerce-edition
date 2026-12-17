import type { Approval } from "./types";

/**
 * Aanvragen voor computertoegang in het gesprek (B264): vraagt een agent toegang tot een map, of wil hij
 * een bestand wijzigen of een programma draaien, dan staat de vraag hier, met wat het betekent, en beslist
 * de gebruiker met één tik. Niets gebeurt vóór die tik; afwijzen laat alles zoals het was.
 */
export function isComputerRequest(a: Approval): boolean {
  if (a.status !== "wacht") return false;
  // B272: ook meekijken naar een venster en bedienen met muis en toetsenbord horen in het gesprek.
  // B305: ook een programma openen en een website openen in de browser.
  return (
    a.title.startsWith("Toegang tot map ") ||
    a.title.startsWith("Meekijken naar het venster van ") ||
    a.title.includes(" bedienen met muis en toetsenbord (") ||
    a.title.startsWith("Programma openen: ") ||
    a.title.startsWith("Website openen in ") ||
    / computer\.[a-z]+ /.test(a.detail)
  );
}
