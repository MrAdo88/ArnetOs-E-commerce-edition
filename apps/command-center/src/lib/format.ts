const euro = new Intl.NumberFormat("nl-NL", { style: "currency", currency: "EUR" });
const dateTime = new Intl.DateTimeFormat("nl-NL", {
  day: "numeric",
  month: "short",
  hour: "2-digit",
  minute: "2-digit",
});

export function formatEuro(amount: number): string {
  return euro.format(amount);
}

export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : dateTime.format(date);
}

/** Percentage van budget, begrensd op 0–100 voor voortgangsbalken. */
export function budgetPercent(spent: number, budget: number): number {
  if (budget <= 0) return 0;
  return Math.min(100, Math.max(0, Math.round((spent / budget) * 100)));
}

/** Centen naar euro's, bijv. 1250 → "€ 12,50". */
export function formatCents(cents: number): string {
  return formatEuro(cents / 100);
}

/** Centen in de valuta van de winkel, bijv. (1250, "USD") → "US$ 12,50". Onbekend → euro. */
export function formatMoney(cents: number, currency: string | null | undefined): string {
  try {
    return new Intl.NumberFormat("nl-NL", { style: "currency", currency: currency || "EUR" }).format(cents / 100);
  } catch {
    return formatCents(cents);
  }
}

/**
 * Euro-invoer van de gebruiker naar centen: "12,50", "12.50", "€ 12" → 1250 / 1200.
 * Leeg → null. Ongeldig of negatief → undefined.
 */
export function parseEuroInput(text: string): number | null | undefined {
  const t = text.replace(/[€\s]/g, "");
  if (t === "") return null;
  if (!/^\d+([.,]\d{1,2})?$/.test(t)) return undefined;
  const [whole, frac = ""] = t.split(/[.,]/);
  return Number(whole) * 100 + Number(frac.padEnd(2, "0"));
}

/** Centen naar invoertekst: 1250 → "12,50", null → "". */
export function centsToInput(cents: number | null): string {
  if (cents === null) return "";
  return `${Math.floor(cents / 100)},${String(cents % 100).padStart(2, "0")}`;
}

/** Bestand → base64 (zonder de "data:…;base64,"-kop). */
export function readBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => reject("Het bestand kon niet gelezen worden");
    r.readAsDataURL(file);
  });
}

/** Melding na het bewaren van een PDF: geopend, of alleen bewaard (met de plek). */
export function pdfMessage(saved: { path: string; opened: boolean }): string {
  return saved.opened ? `PDF bewaard en geopend: ${saved.path}` : `PDF bewaard in ${saved.path} (niet automatisch geopend)`;
}

/** Kwartaal in gewone woorden (B343): "2026-Q4" → "okt–dec 2026". Onbekende vorm blijft zoals hij is. */
export function quarterLabel(q: string): string {
  const m = /^(\d{4})-Q([1-4])$/.exec(q.trim());
  if (!m) return q;
  const names = ["jan–mrt", "apr–jun", "jul–sep", "okt–dec"];
  return `${names[Number(m[2]) - 1]} ${m[1]}`;
}

/** Ontbrekende instellingen uit de kern in gewone woorden (B343); de kern zelf houdt zijn vaste namen. */
export function plainMissing(item: string): string {
  return item === "e-mailserver (SMTP)" ? "de gegevens van je e-mailprovider (om e-mail te versturen)" : item;
}
