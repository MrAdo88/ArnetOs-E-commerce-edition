import type { Approval, LogEntry, ShellLine, WorkItem, WorkStep } from "./types";

/**
 * Live Shell (B159): dezelfde regels als `crates/arnet-core/src/liveshell.rs`, voor de demo-backend.
 * In de echte app maakt de kern de regels; de interface toont ze alleen.
 */

export const SHELL_MAX_LINES = 300;
export const SHELL_MAX_CHARS = 180;
const M = "••••";

// Zelfde patronen als gevoelig.rs (afschermen): geheimen, e-mail, IBAN, kaartnummers, telefoon.
const GEHEIM = /\b(?:sk|pk|api)[_-][a-z0-9_-]{20,}|\b(?:ghp|gho|ghu|ghs|ghr)_[a-z0-9_]{36,}|-----BEGIN (?:RSA |EC |DSA )?PRIVATE KEY-----|\b(?:bearer|token|password|wachtwoord|secret|geheim|key|sleutel)\s*[=:]\s*\S{8,}|\bxox[abp]-[a-z0-9-]{10,}|\bAKIA[0-9A-Z]{16}\b/gi;
const EMAIL = /\b[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}\b/gi;
const IBAN = /\b[a-z]{2}\d{2}[a-z]{4}\d{7,10}\b|\b[a-z]{2}\d{2}(?:\s?[a-z0-9]{4}){3,7}\b/gi;
const KAART = /\b\d{4}[\s-]?\d{4}[\s-]?\d{4}[\s-]?\d{4}\b/g;
const TELEFOON = /(?:\+|%2[bB]|\b00)\d{2}[\s.-]?\(?\d{1,4}\)?(?:[\s.-]?\d{2,4}){2,4}\b|\b06[\s-]?\d{8}\b|\b\d{3}-\d{2}-\d{4}\b/g;

function luhn(s: string): boolean {
  const d = [...s].filter((c) => c >= "0" && c <= "9").map(Number);
  if (d.length !== 16) return false;
  const sum = d.reverse().reduce((t, x, i) => t + (i % 2 ? (x * 2 > 9 ? x * 2 - 9 : x * 2) : x), 0);
  return sum % 10 === 0;
}

export function maskShellText(text: string): string {
  return text
    .replace(GEHEIM, M)
    .replace(EMAIL, M)
    .replace(IBAN, (m) => ([...m].filter((c) => c >= "0" && c <= "9").length >= 9 ? M : m))
    .replace(KAART, (m) => (luhn(m) ? M : m))
    .replace(TELEFOON, M);
}

// eslint-disable-next-line no-control-regex
const ESCAPES = /[\u001b\u009b](?:\[[0-?]*[ -/]*[@-~]|\][^\u0007\u009c\u001b]*(?:\u0007|\u009c|\u001b.)?|.)?/g;
// eslint-disable-next-line no-control-regex
const CONTROL = /[\u0000-\u0008\u000b-\u001f\u007f-\u009f​-‏‪-‮⁦-⁩﻿]/g;

/** Terminal-escapes en stuurtekens weg, witruimte tot één spatie, ingekort tot SHELL_MAX_CHARS. */
export function cleanShellText(text: string): string {
  const out = text.replace(ESCAPES, "").replace(/\s+/g, " ").replace(CONTROL, "").trim();
  const chars = [...out];
  return chars.length > SHELL_MAX_CHARS ? `${chars.slice(0, SHELL_MAX_CHARS - 1).join("").trimEnd()}…` : out;
}

const STATE: Record<string, string> = {
  QUEUED: "in de wachtrij",
  RUNNING: "bezig",
  BLOCKED: "geblokkeerd",
  VERIFYING: "wordt gecontroleerd",
  FAILED: "mislukt",
  COMPLETED: "klaar",
  APPROVAL_REQUIRED: "wacht op jouw akkoord",
  CANCELLED: "geannuleerd",
};

const firstLine = (s: string) => s.split("\n").map((l) => l.trim()).find((l) => l) ?? "";
const mk = (key: string, at: string, text: string): ShellLine => ({ key, at, text: cleanShellText(maskShellText(text)) });

/** Demo: dezelfde samenvoeging als liveshell::feed. `log` nieuwste eerst, zoals readLog. */
export function buildShellLines(
  limit: number,
  log: LogEntry[],
  work: WorkItem[],
  steps: Map<number, WorkStep[]>,
  approvals: Approval[],
  /** B222: winkelacties (zelfde regels als liveshell.rs). */
  business: { op_key: string; created_at: string; routine: boolean; title: string; status: string; updated_at: string }[] = [],
): ShellLine[] {
  const n = Math.min(Math.max(1, limit), SHELL_MAX_LINES);
  const lines: ShellLine[] = [];
  const seen = new Map<string, number>();
  for (const e of [...log.slice(0, n)].reverse()) {
    const nr = seen.get(e.time) ?? 0;
    seen.set(e.time, nr + 1);
    const d = firstLine(e.detail);
    lines.push(mk(`log:${e.time}:${nr}`, e.time, d ? `${e.actor}: ${e.action} — ${d}` : `${e.actor}: ${e.action}`));
  }
  const byId = new Map(work.map((w) => [w.id, w]));
  const allSteps = [...steps.entries()].flatMap(([item, list]) => list.map((s) => ({ item, s }))).sort((a, b) => b.s.id - a.s.id).slice(0, n);
  for (const { item, s } of allSteps) {
    const w = byId.get(item);
    if (!w) continue;
    const what = s.tool ? `${s.kind} ${s.tool}` : s.kind;
    const out = firstLine(s.output);
    const mark = s.ok ? "" : " ✕";
    lines.push(mk(`step:${s.id}`, s.at, out ? `#${item} ${w.agent_name}: ${what}${mark} → ${out}` : `#${item} ${w.agent_name}: ${what}${mark}`));
  }
  const roots = work.filter((w) => w.parent_id === null).sort((a, b) => b.updated_at.localeCompare(a.updated_at) || b.id - a.id).slice(0, n);
  for (const w of roots) lines.push(mk(`work:${w.id}:${w.state}:${w.updated_at}`, w.updated_at, `Werk #${w.id} ${w.agent_name}: ${STATE[w.state] ?? "onbekende stand"} — ${w.title}`));
  for (const a of [...approvals].sort((x, y) => y.id - x.id).slice(0, n)) {
    lines.push(mk(`appr:${a.id}:new`, a.created_at, `Akkoord gevraagd door ${a.agent_name}: ${a.title}`));
    if (a.decided_at) lines.push(mk(`appr:${a.id}:${a.status}`, a.decided_at, `Akkoord ${a.status}: ${a.title}`));
  }
  const NEXT: Record<string, string> = {
    bezig: "UITVOEREN",
    gedaan: "UITGEVOERD → GECONTROLEERD ✓",
    onzeker: "ONZEKER: kijk in de winkel",
    wacht_op_recht: "WACHT OP RECHT (gaat vanzelf door)",
    mislukt: "MISLUKT ✕",
    afgewezen: "AFGEWEZEN",
  };
  for (const b of [...business].sort((x, y) => y.created_at.localeCompare(x.created_at)).slice(0, n)) {
    lines.push(mk(`biz:${b.op_key}:new`, b.created_at, `Winkel: ${b.title} — ${b.routine ? "KLAARGEZET → ROUTINE (binnen jouw regels)" : "KLAARGEZET → WACHT OP JOU"}`));
    if (NEXT[b.status]) lines.push(mk(`biz:${b.op_key}:${b.status}`, b.updated_at, `Winkel: ${b.title} — ${NEXT[b.status]}`));
  }
  lines.sort((a, b) => (a.at < b.at ? -1 : a.at > b.at ? 1 : a.key < b.key ? -1 : a.key > b.key ? 1 : 0));
  return lines.slice(-n);
}

/** Tijd voor in de shell: lokale klok (UU:MM:SS). Onleesbaar tijdstip = leeg, niet verzonnen. */
export function shellTime(at: string): string {
  const d = new Date(at);
  if (Number.isNaN(d.getTime())) return "";
  return d.toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
}
