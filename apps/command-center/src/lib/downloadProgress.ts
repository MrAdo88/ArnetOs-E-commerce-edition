/** Never show 100% until the source explicitly reports a completed download. */
export function downloadPercent(
  fraction: number | null,
  state: "wachtrij" | "bezig" | "klaar" | "mislukt" | "geannuleerd",
): number | null {
  if (fraction === null || !Number.isFinite(fraction) || fraction < 0 || fraction > 1) return null;
  const measured = Math.round(fraction * 100);
  return state === "klaar" ? measured : Math.min(99, measured);
}
