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
