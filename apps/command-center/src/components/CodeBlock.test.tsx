// B413: code in de ARIA-chat als codekaart (taal, Kopiëren, kleuren, regelnummers, diff).
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeBlock, isDiff, langOf, MessageWithCode, tokenize } from "./CodeBlock";
import { RichText } from "./ReportCard";

afterEach(cleanup);

const TSX = `export function Knop({ step }: { step: number }) {
  // volgende stap
  return <button className="w-full" onClick={() => setStep(step + 1)}>{"Continue"}</button>;
}`;

describe("tokenize", () => {
  it("geeft samengevoegd precies de invoer terug, voor elke taal", () => {
    for (const [code, lang] of [
      [TSX, "tsx"],
      ["fn main<'a>(x: &'a str) -> char { let c = 'x'; println!(\"{x}\"); c }", "rust"],
      ["def f(x):\n    # uitleg\n    return 'a' + str(3)", "python"],
      ['{"naam": "ARNET", "n": 3, "aan": true}', "json"],
      ["<div class=\"a\"><!-- x --></div>", "html"],
      [".a { color: #fff; margin: 4px; }", "css"],
      ["SELECT * FROM t WHERE id = 'x' -- uitleg", "sql"],
      ["echo $HOME # thuis", "bash"],
      ["/* open blokcommentaar zonder einde", "ts"],
      ["gewone tekst", "onbekend"],
    ]) {
      expect(tokenize(code, lang).map((t) => t.s).join("")).toBe(code);
    }
  });

  it("kleurt sleutelwoorden, tekst, getallen, commentaar, tags en attributen", () => {
    const toks = tokenize(TSX, "tsx");
    const of = (s: string) => toks.find((t) => t.s === s)?.c;
    expect(of("export")).toBe("tk-kw");
    expect(of("return")).toBe("tk-kw");
    expect(of('"w-full"')).toBe("tk-str");
    expect(of("1")).toBe("tk-num");
    expect(of("// volgende stap")).toBe("tk-com");
    expect(of("<button")).toBe("tk-tag");
    expect(of("className")).toBe("tk-attr");
    expect(of("setStep")).toBe("tk-fn");
    expect(toks.filter((t) => t.c === "tk-tag").map((t) => t.s)).toEqual(["<button", "</button>"]);
  });

  it("een woord met hoofdletter in JSX-tekst is geen type, in een typeplek wel", () => {
    const toks = tokenize('<button>Back</button>; const x: Foo = new Bar(); Baz.run;', "tsx");
    const of = (w: string) => toks.find((t) => t.s === w)?.c ?? null;
    expect(of("Back")).toBeNull();
    expect(of("Foo")).toBe("tk-type");
    expect(of("Bar")).toBe("tk-fn");
    expect(of("Baz")).toBe("tk-type");
  });

  it("Rust: een lifetime is geen tekst, de rest van de regel blijft gekleurd", () => {
    const toks = tokenize("fn f<'a>(x: &'a str) -> u8 { 3 }", "rs");
    expect(toks.some((t) => t.c === "tk-str")).toBe(false);
    expect(toks.find((t) => t.s === "3")?.c).toBe("tk-num");
  });
});

describe("langOf en isDiff", () => {
  it("taal uit een label of bestandsnaam", () => {
    expect(langOf("tsx").label).toBe("TypeScript");
    expect(langOf("apps/command-center/src/components/AriaOutput.tsx").label).toBe("TypeScript");
    expect(langOf("crates/arnet-core/src/ai.rs").label).toBe("Rust");
    expect(langOf("").label).toBe("Code");
    expect(langOf("py").label).toBe("Python");
  });
  it("herkent een diff ook zonder label", () => {
    expect(isDiff("diff", "x")).toBe(true);
    expect(isDiff("", "--- a/x.ts\n+++ b/x.ts\n@@ regel 1 @@\n-oud\n+nieuw")).toBe(true);
    expect(isDiff("", "- een opsomming\n- nog een")).toBe(false);
  });
});

describe("CodeBlock", () => {
  it("toont de taal en kopieert de code", async () => {
    const write = vi.fn().mockResolvedValue(undefined);
    Object.assign(navigator, { clipboard: { writeText: write } });
    render(<CodeBlock code={TSX} lang="tsx" />);
    expect(screen.getByRole("figure", { name: "Codeblok: TypeScript" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Code kopiëren" }));
    await waitFor(() => expect(write).toHaveBeenCalledWith(TSX));
    expect(await screen.findByRole("button", { name: "Gekopieerd" })).toBeTruthy();
  });

  it("diff: regels erbij groen, eraf rood, zonder het teken mee te kleuren", () => {
    const { container } = render(<CodeBlock code={"--- a/x.tsx\n+++ b/x.tsx\n@@ regel 3 @@\n const a = 1;\n-const b = 2;\n+const b = 3;"} lang="diff" />);
    expect(screen.getByRole("figure", { name: "Codeblok: Diff" })).toBeTruthy();
    expect(container.querySelectorAll(".cb-add")).toHaveLength(1);
    expect(container.querySelectorAll(".cb-del")).toHaveLength(1);
    expect(container.querySelector(".cb-add .tk-kw")?.textContent).toBe("const");
  });
});

describe("MessageWithCode (stapmeldingen van ARIA)", () => {
  it("een gelezen stuk broncode wordt een codekaart met regelnummers", () => {
    const msg = 'apps/command-center/src/components/AriaOutput.tsx, regels 120-122 van 327:\n120: seen.add(f.kind);\n121: slides.push({ key: "x" });\n122: }\n(… het bestand heeft 327 regels; lees verder vanaf regel 123)';
    const { container } = render(<MessageWithCode text={msg} />);
    expect(screen.getByRole("figure", { name: /Codeblok: .*AriaOutput\.tsx \(TypeScript\)/ })).toBeTruthy();
    expect([...container.querySelectorAll(".cb-num")].map((n) => n.textContent)).toEqual(["120", "121", "122"]);
    expect(container.querySelector(".cb-body")!.textContent).not.toContain("120:");
    expect(screen.getByText(/lees verder vanaf regel 123/)).toBeTruthy();
  });

  it("zoektreffers worden een codekaart", () => {
    const msg = "Gezocht op de woorden: aria\napps/a/nl.ts:23: \"group.aria\": \"ARIA\",\ncrates/x/src/ai.rs:176: /// De opdracht\n(… meer dan 50 treffers)";
    const { container } = render(<MessageWithCode text={msg} />);
    expect(screen.getByRole("figure", { name: /Zoektreffers/ })).toBeTruthy();
    expect([...container.querySelectorAll(".cb-num")].map((n) => n.textContent)).toEqual(["nl.ts:23", "ai.rs:176"]);
    expect(screen.getByText("Gezocht op de woorden: aria")).toBeTruthy();
  });

  it("een codevoorstel met ```diff toont tekst en een diffkaart", () => {
    const msg = 'Klaar om "a.tsx" aan te passen. Bevestig dit eerst.\n```diff\n--- a/a.tsx\n+++ b/a.tsx\n@@ regel 1 @@\n-<span>A</span>\n+<img alt="" />\n```';
    const { container } = render(<MessageWithCode text={msg} />);
    expect(screen.getByText(/Bevestig dit eerst/)).toBeTruthy();
    expect(screen.getByRole("figure", { name: "Codeblok: Diff" })).toBeTruthy();
    expect(container.textContent).not.toContain("```");
  });

  it("gewone tekst blijft gewone tekst", () => {
    const { container } = render(<MessageWithCode text={"Weer in Breda: 12 graden"} />);
    expect(container.querySelector(".cb")).toBeNull();
    expect(container.textContent).toBe("Weer in Breda: 12 graden");
  });
});

describe("RichText", () => {
  it("een codeblok in een ARIA-antwoord wordt een codekaart met de taal", () => {
    render(<RichText text={"Zo doe je dat:\n\n```tsx\n" + TSX + "\n```\n\nKlaar."} />);
    expect(screen.getByRole("figure", { name: "Codeblok: TypeScript" })).toBeTruthy();
    expect(screen.getByText("Klaar.")).toBeTruthy();
  });
});
