/**
 * Parse a user-confirmed EUR-per-USD exchange rate into integer parts-per-million.
 * No floating-point rounding: ambiguous formats and >6 decimal places fail closed.
 * The native FinOps layer independently validates the allowed range.
 */
export function parseFxRatePpm(text: string): number | undefined {
  const value = text.trim();
  if (!/^\d+(?:[.,]\d{1,6})?$/.test(value)) return undefined;
  const [whole, fraction = ""] = value.split(/[.,]/);
  const units = Number(whole);
  if (!Number.isSafeInteger(units) || units > 3) return undefined;
  const ppm = units * 1_000_000 + Number(fraction.padEnd(6, "0"));
  return ppm >= 100_000 && ppm <= 3_000_000 ? ppm : undefined;
}
