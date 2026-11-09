/**
 * PAC URLs can contain embedded credentials or signed query parameters.
 * Only disclose that a system PAC configuration exists; never echo its URL.
 */
export function proxyPacNotice(pac: string | null | undefined): string {
  if (!pac) return "";
  return " Deze computer gebruikt een automatisch configuratiebestand (adres afgeschermd voor privacy); dat kan ARNET niet lezen. Werkt internet niet? Vul dan het proxy-adres hieronder in.";
}
