import type { CommanderPlan, CommanderStep, CommanderWorkflow } from "./types";
import FLOWS from "../../../../crates/arnet-core/data/werkstromen.json";

/**
 * Task Commander (B164): dezelfde regels als `crates/arnet-core/src/commander.rs`, voor de demo-backend
 * en het scherm (velden tonen). In de echte app controleert en start de kern het plan.
 */

export const MAX_STEPS = 8;
const MAX_TEXT = 2000;
const long = (s: string, max: number) => [...s].length > max;

export function validatePlan(plan: CommanderPlan, avail: string[]): CommanderPlan {
  const goal = plan.goal.trim();
  if (!goal || long(goal, MAX_TEXT)) throw "Beschrijf het doel (max. 2.000 tekens)";
  if (!avail.includes(plan.coordinator)) throw `De samenvoegende agent '${plan.coordinator}' is niet beschikbaar in jouw editie of team`;
  if (plan.steps.length === 0 || plan.steps.length > MAX_STEPS) throw `Een plan heeft 1 tot ${MAX_STEPS} stappen`;
  const steps: CommanderStep[] = [];
  for (const s of plan.steps) {
    const key = s.key.trim();
    if (!key || steps.some((x) => x.key === key)) throw "Elke stap heeft een eigen nummer";
    if (!avail.includes(s.agent)) throw `Stap ${key}: agent '${s.agent}' is niet beschikbaar in jouw editie of team`;
    const title = s.title.trim();
    const description = s.description.trim();
    if (!title || long(title, 200)) throw `Stap ${key}: geef een korte titel (max. 200 tekens)`;
    if (!description || long(description, MAX_TEXT) || long(s.criteria ?? "", MAX_TEXT)) throw `Stap ${key}: beschrijf wat de agent moet doen (max. 2.000 tekens)`;
    const after = [...new Set((s.after ?? []).map((a) => a.trim()).filter(Boolean))];
    steps.push({ key, agent: s.agent, title, description, criteria: (s.criteria ?? "").trim(), after });
  }
  for (const s of steps)
    for (const a of s.after) {
      if (!steps.some((x) => x.key === a)) throw `Stap ${s.key}: wacht op stap ${a}, maar die bestaat niet`;
      if (a === s.key) throw `Stap ${s.key} kan niet op zichzelf wachten`;
    }
  for (const s of steps)
    if (steps.filter((x) => x.after.includes(s.key)).length > 1)
      throw `Stap ${s.key} is voorwaarde voor meer dan één stap; laat hem bij één stap horen (de rest gebeurt tegelijk)`;
  if (planOrder(steps).length !== steps.length) throw "De stappen wachten in een kring op elkaar";
  return { goal, coordinator: plan.coordinator, steps };
}

/** Volgorde voor het aanmaken: [index in steps, index van de bovenliggende stap in deze volgorde]. */
export function planOrder(steps: CommanderStep[]): [number, number | null][] {
  const parentOf = (i: number) => steps.findIndex((x) => x.after.includes(steps[i].key));
  const out: [number, number | null][] = [];
  const queue: [number, number | null][] = steps.map((_, i) => i).filter((i) => parentOf(i) < 0).map((i) => [i, null]);
  while (queue.length) {
    const [i, p] = queue.shift()!;
    if (out.some(([x]) => x === i) || out.length > steps.length) continue;
    out.push([i, p]);
    const pos = out.length - 1;
    steps.forEach((x, j) => {
      if (steps[i].after.includes(x.key)) queue.push([j, pos]);
    });
  }
  return out;
}

/** De [velden] in een tekst, in volgorde, zonder dubbele. */
export function planFields(text: string): string[] {
  const out: string[] = [];
  let rest = text;
  for (;;) {
    const a = rest.indexOf("[");
    if (a < 0) break;
    const b = rest.indexOf("]", a + 1);
    if (b < 0) break;
    const name = rest.slice(a + 1, b).trim();
    if (name && [...name].length <= 40 && !name.includes("[") && !out.includes(name)) out.push(name);
    rest = rest.slice(b + 1);
  }
  return out;
}

export const fillText = (text: string, values: Record<string, string>) => Object.entries(values).reduce((t, [k, v]) => t.split(`[${k}]`).join(v.trim()), text);

export function checkValues(names: string[], values: Record<string, string>) {
  const missing = names.find((n) => !values[n]?.trim());
  if (missing) throw `Vul eerst [${missing}] in`;
  if (Object.values(values).some((v) => long(v, 500))) throw "Een ingevuld veld is hooguit 500 tekens";
}

export const fieldsOfPlan = (p: CommanderPlan) => planFields([p.goal, ...p.steps.flatMap((s) => [s.title, s.description, s.criteria ?? ""])].join(" "));

/** Zelfde als short_title in commander.rs: een lang ingevuld veld maakt de titel niet ongeldig. */
const shortTitle = (t: string) => ([...t].length <= 200 ? t : `${[...t].slice(0, 199).join("").trimEnd()}…`);

export const fillPlan = (p: CommanderPlan, values: Record<string, string>): CommanderPlan => ({
  goal: fillText(p.goal, values),
  coordinator: p.coordinator,
  steps: p.steps.map((s) => ({ ...s, title: shortTitle(fillText(s.title, values)), description: fillText(s.description, values), criteria: fillText(s.criteria ?? "", values) })),
});

/** Teksten van de hoofdopdracht en de stappen, zoals commander::start ze maakt. */
export function planTexts(plan: CommanderPlan, names: Record<string, string>) {
  const overview = plan.steps.map((s) => `${s.key}. ${names[s.agent] ?? s.agent}: ${s.title}${s.after.length ? ` (na stap ${s.after.join(", ")})` : ""}`).join("\n");
  return {
    rootTitle: `Plan: ${[...plan.goal].slice(0, 180).join("")}`,
    rootDescription: `Doel: ${plan.goal}\n\nPlan (goedgekeurd door de gebruiker):\n${overview}\n\nVoeg de resultaten van de stappen samen tot één eindresultaat voor de gebruiker. Verzin niets wat niet in de resultaten staat. Een wijziging die nog op goedkeuring wacht, noem je klaargezet, niet gedaan.`,
    stepDescription: (s: CommanderStep) => `${s.description}${s.after.length ? "\n\nGebruik de resultaten van de stap(pen) waar je op wachtte." : ""}\n\nDit is stap ${s.key} van het plan: ${plan.goal}`,
  };
}

/** Ingebouwde werkstromen uit hetzelfde databestand als de kern, met beschikbaarheid voor dit team. */
export function builtinWorkflows(avail: string[]): CommanderWorkflow[] {
  return (FLOWS.workflows as { id: string; name: string; description: string; plan: CommanderPlan }[]).map((f) => describeWorkflow(`ingebouwd:${f.id}`, f.name, f.description, f.plan, true, 0, avail));
}

export function describeWorkflow(id: string, name: string, description: string, plan: CommanderPlan, builtin: boolean, uses: number, avail: string[]): CommanderWorkflow {
  const missing = [...new Set([plan.coordinator, ...plan.steps.map((s) => s.agent)].filter((a) => !avail.includes(a)))].sort();
  return { id, name, description, plan, builtin, uses, fields: fieldsOfPlan(plan), available: missing.length === 0, missing };
}
