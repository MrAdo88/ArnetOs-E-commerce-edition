// Vertaalsysteem (B100, teams fase C): Nederlands, Engels en Arabisch (rechts naar links).
// - Echte vertaalsleutels: nl.ts is de bron, en.ts en ar.ts moeten dezelfde sleutels hebben (TypeScript).
// - De interfacetaal komt uit de weergave (ui_language); "" = nog niet gekozen → Nederlands, en de
//   wizard stelt de taal van de computer voor.
// - Datum, tijd en getallen in de notatie van de taal; de tijdzone is een aparte instelling.

import { createContext, useContext, useMemo, type ReactNode } from "react";
import { nl, type Key } from "./nl";
import { en } from "./en";
import { ar } from "./ar";
import type { UiLang } from "../lib/types";

export type { Key };
export const LANGS: UiLang[] = ["nl", "en", "ar"];
const DICTS: Record<UiLang, Record<Key, string>> = { nl, en, ar };
const LOCALES: Record<UiLang, string> = { nl: "nl-NL", en: "en-GB", ar: "ar" };

export type Vars = Record<string, string | number>;

export function translate(lang: UiLang, key: Key, vars?: Vars): string {
  let text = DICTS[lang][key] ?? nl[key] ?? key;
  if (vars) for (const [k, v] of Object.entries(vars)) text = text.split(`{${k}}`).join(String(v));
  return text;
}

export function hasKey(key: string): key is Key {
  return key in nl;
}

/** Taal van de computer als voorstel (alleen nl, en of ar; anders Engels, behalve Nederlands). */
export function systemLang(): UiLang {
  const list = typeof navigator !== "undefined" ? [...(navigator.languages ?? []), navigator.language] : [];
  for (const l of list) {
    const base = (l ?? "").toLowerCase().split("-")[0];
    if (base === "nl" || base === "en" || base === "ar") return base;
  }
  return "nl";
}

export function dirOf(lang: UiLang): "rtl" | "ltr" {
  return lang === "ar" ? "rtl" : "ltr";
}

/** Bekende foutmeldingen uit de kern (Nederlands) → vertaalsleutel. */
const ERRORS: [RegExp, Key][] = [
  [/^Vul een geldig e-mailadres in/, "err.email"],
  [/^Het wachtwoord heeft 8 tot 128 tekens/, "err.passwordLength"],
  [/^E-mailadres of wachtwoord klopt niet/, "err.wrongPassword"],
  [/^Er bestaat al een account/, "err.exists"],
  [/^Kies een sterker wachtwoord/, "err.weak"],
  [/^Vul de code uit de mail in/, "err.code"],
  [/^De code is verlopen/, "err.codeExpired"],
  [/^Te veel pogingen/, "err.tooMany"],
  [/niet bereikbaar/, "err.unreachable"],
  [/^Inloggen met (\w+) is geannuleerd/, "err.cancelled"],
  [/^Inloggen met (\w+) duurde te lang/, "err.timeout"],
  [/^Inloggen met (\w+) staat nog niet aan/, "err.providerOff"],
  [/klopte niet \(state\)/, "err.state"],
  [/sessie is verlopen/, "err.expiredSession"],
  [/^De naam van een agent is 1 tot 40 tekens/, "err.agentName"],
  [/^Een team heeft hooguit 40 agents/, "err.teamMax"],
  [/^Draag het werk over aan een andere/, "err.transfer"],
  [/^Vul eerst bij Instellingen het Supabase-adres/, "err.notConfigured"],
  [/^Kies minstens één agent/, "wiz.err.team"],
];

export function translateError(lang: UiLang, message: string): string {
  if (lang === "nl") return message;
  for (const [re, key] of ERRORS) {
    const m = message.match(re);
    if (m) return translate(lang, key, { provider: m[1] ?? "" });
  }
  return message;
}

interface I18n {
  lang: UiLang;
  dir: "rtl" | "ltr";
  t: (key: Key, vars?: Vars) => string;
  /** Foutmelding uit de kern in de gekozen taal (onbekend = zoals hij is). */
  tErr: (message: string) => string;
  /** Pagina- of groepnaam: vertaling als die bestaat, anders de Nederlandse naam. */
  label: (key: string, fallback: string) => string;
  number: (n: number) => string;
  date: (iso: string) => string;
}

const make = (lang: UiLang): I18n => ({
  lang,
  dir: dirOf(lang),
  t: (key, vars) => translate(lang, key, vars),
  tErr: (m) => translateError(lang, m),
  label: (key, fallback) => (lang === "nl" || !hasKey(key) ? fallback : translate(lang, key)),
  number: (n) => new Intl.NumberFormat(LOCALES[lang]).format(n),
  date: (iso) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? iso : new Intl.DateTimeFormat(LOCALES[lang], { dateStyle: "medium", timeStyle: "short" }).format(d);
  },
});

const Ctx = createContext<I18n>(make("nl"));

export function I18nProvider({ lang, children }: { lang: UiLang; children: ReactNode }) {
  const value = useMemo(() => make(lang), [lang]);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useT(): I18n {
  return useContext(Ctx);
}
