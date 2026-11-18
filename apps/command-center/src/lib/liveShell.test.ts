import { describe, expect, it } from "vitest";
import { buildShellLines, cleanShellText, maskShellText, SHELL_MAX_CHARS, shellTime } from "./liveShell";

// Zelfde gevallen als de kerntests in crates/arnet-core/src/liveshell.rs (B158).
describe("Live Shell-regels (demo volgt de kern)", () => {
  it("terminal-escapes en stuurtekens weg, ingekort", () => {
    expect(cleanShellText("\u001b[31mrood\u001b[0m tekst")).toBe("rood tekst");
    expect(cleanShellText("titel\u001b]0;nep venster\u0007 na")).toBe("titel na");
    expect(cleanShellText("a\b\bb\r\nc\td")).toBe("ab c d");
    expect(cleanShellText("links‮rechts")).toBe("linksrechts");
    const c = cleanShellText("x".repeat(500));
    expect([...c]).toHaveLength(SHELL_MAX_CHARS);
    expect(c.endsWith("…")).toBe(true);
  });

  it("geheimen en persoonsgegevens afgeschermd", () => {
    const m = maskShellText("token: abcdefgh12345678 en sk-abcdefghijklmnopqrstuvwxyz klant@winkel.nl NL91ABNA0417164300");
    expect(m).not.toMatch(/abcdefgh12345678|sk-abc|klant@|NL91ABNA/);
    expect(m).toMatch(/••••/);
  });

  it("samenvoegen op tijd, oudste eerst, begrensd; leeg blijft leeg", () => {
    expect(buildShellLines(50, [], [], new Map(), [])).toEqual([]);
    const log = [{ time: "2020-01-01T10:00:09Z", actor: "gebruiker", action: "Werkstroom gestart", detail: "#1 test" }];
    const lines = buildShellLines(50, log, [], new Map(), []);
    expect(lines).toEqual([{ key: "log:2020-01-01T10:00:09Z:0", at: "2020-01-01T10:00:09Z", text: "gebruiker: Werkstroom gestart — #1 test" }]);
  });

  it("onleesbare tijd = leeg, niet verzonnen", () => {
    expect(shellTime("geen tijd")).toBe("");
    expect(shellTime("2020-01-01T10:00:09Z")).toMatch(/^\d{2}:\d{2}:09$/);
  });
});
