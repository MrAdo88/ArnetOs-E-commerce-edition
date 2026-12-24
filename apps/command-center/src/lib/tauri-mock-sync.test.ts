import { describe, expect, it } from "vitest";
import libRs from "../../src-tauri/src/lib.rs?raw";
import apiTs from "./api.ts?raw";
import mockBackendTs from "./mock/backend.ts?raw";

// Fase 3: mock.ts is opgesplitst; de demo-backend (const api) staat nu in mock/backend.ts.
const mockTs = mockBackendTs;

/**
 * Synchronisatietest Tauri <-> demo-backend (mock.ts).
 *
 * De echte app roept Rust-opdrachten aan die in src-tauri/src/lib.rs in `generate_handler![...]` staan.
 * De demo-/testmodus gebruikt `createMockBackend()` uit mock.ts. Deze test leest de bronbestanden en
 * controleert dat:
 *  1. elke geregistreerde Tauri-opdracht ergens in de schermcode wordt aangeroepen (of bewust is uitgezonderd);
 *  2. elke `invoke("...")` in de schermcode ook echt geregistreerd is (anders faalt de knop in de app);
 *  3. elke methode van de echte backend (`tauriBackend`) ook in de demo-backend (`mock.ts`) bestaat.
 * Zo valt het meteen op als een nieuwe opdracht maar aan één kant wordt toegevoegd.
 */

const rustModules = import.meta.glob("../../src-tauri/src/*.rs", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const srcModules = import.meta.glob("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** Opdrachten die bewust niet vanuit de schermcode worden aangeroepen. Leeg = geen uitzonderingen. */
const NIET_VANUIT_SCHERM: string[] = [];

function registeredCommands(source: string): string[] {
  const lines = source.split(/\r?\n/);
  const start = lines.findIndex((l) => l.includes("generate_handler!["));
  if (start < 0) throw new Error("generate_handler![ niet gevonden in lib.rs");
  const out: string[] = [];
  for (let i = start + 1; i < lines.length; i++) {
    const t = lines[i].replace(/\/\/.*$/, "").trim();
    if (t.startsWith("])")) break;
    for (const part of t.split(",")) {
      const name = part.trim();
      if (name) out.push(name.split("::").pop() as string);
    }
  }
  return out;
}

function invokedCommands(): Map<string, string> {
  const found = new Map<string, string>();
  // Ook met TypeScript-generics zoals invoke<Page<Workflow>>("n8n_workflows").
  const re = /\binvoke\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*\(\s*["'`]([A-Za-z0-9_:]+)["'`]/g;
  for (const [file, text] of Object.entries(srcModules)) {
    if (/\.test\.tsx?$/.test(file) || file.includes("tauri-mock-sync")) continue;
    for (const m of text.matchAll(re)) if (!found.has(m[1])) found.set(m[1], file);
  }
  return found;
}

function objectKeys(source: string, marker: string, indent: string): string[] {
  const start = source.indexOf(marker);
  if (start < 0) throw new Error(`${marker} niet gevonden`);
  const keys: string[] = [];
  const lines = source.slice(start).split(/\r?\n/).slice(1);
  const keyRe = new RegExp(`^${indent}(?:async )?([A-Za-z0-9_]+)\\s*[:(]`);
  for (const line of lines) {
    if (line.startsWith(indent.trimEnd() + "};") || line === "};" || line === "  };") break;
    const m = keyRe.exec(line);
    if (m) keys.push(m[1]);
  }
  return keys;
}

describe("Tauri-opdrachten, api.ts en mock.ts lopen gelijk", () => {
  const registered = registeredCommands(libRs);
  const invoked = invokedCommands();

  it("leest een geloofwaardig aantal geregistreerde opdrachten", () => {
    expect(registered.length).toBeGreaterThan(500);
    expect(new Set(registered).size).toBe(registered.length);
    expect(Object.keys(rustModules).length).toBeGreaterThan(5);
  });

  it("elke invoke(...) in de schermcode is als Tauri-opdracht geregistreerd", () => {
    const reg = new Set(registered);
    const missing = [...invoked].filter(([name]) => !reg.has(name)).map(([name, file]) => `${name} (${file})`);
    expect(missing, "aangeroepen maar niet geregistreerd in generate_handler!").toEqual([]);
  });

  it("elke geregistreerde Tauri-opdracht wordt vanuit de schermcode aangeroepen", () => {
    const unused = registered.filter((name) => !invoked.has(name) && !NIET_VANUIT_SCHERM.includes(name));
    expect(unused, "geregistreerd maar nergens aangeroepen (of zet hem bewust in NIET_VANUIT_SCHERM)").toEqual([]);
  });

  it("elke methode van de echte backend bestaat ook in de demo-backend (mock.ts)", () => {
    const real = objectKeys(apiTs, "export const tauriBackend: Backend = {", "  ");
    const demo = new Set(objectKeys(mockTs, "const api: Backend = {", "    "));
    expect(real.length).toBeGreaterThan(500);
    expect(demo.size).toBeGreaterThan(500);
    const missing = real.filter((k) => !demo.has(k));
    expect(missing, "in api.ts (tauriBackend) maar niet in mock.ts").toEqual([]);
  });
});
