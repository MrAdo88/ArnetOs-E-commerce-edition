import { describe, expect, it } from "vitest";
import { asset, beoordeel, grootteTekst, herken, kies } from "./githubSoftware";
import type { GithubRelease, GithubRepo } from "./types";

// Dezelfde gevallen als github_software::tests in de kern (B550): de demo-backend volgt dezelfde regels.
describe("GitHub-software: zelfde regels als de kern", () => {
  it("herkent bestanden per systeem, processor en soort", () => {
    const t = (n: string) => herken(n).join("/");
    const cases: [string, string][] = [
      ["App-1.2.0-x64.msi", "windows/x64/msi"], ["App_Setup_1.2.0_arm64.exe", "windows/arm64/exe"], ["app-1.2.0-universal.dmg", "macos/universal/dmg"],
      ["App-1.2.0-arm64.dmg", "macos/arm64/dmg"], ["app_1.2.0_amd64.deb", "linux/x64/deb"], ["app-1.2.0.aarch64.rpm", "linux/arm64/rpm"],
      ["App-1.2.0.AppImage", "linux//appimage"], ["tool-v1-x86_64-unknown-linux-musl.tar.gz", "linux/x64/tar"], ["tool-v1-aarch64-apple-darwin.tar.gz", "macos/arm64/tar"],
      ["tool-v1-x86_64-pc-windows-msvc.zip", "windows/x64/zip"], ["tool-v1-i686-pc-windows-gnu.zip", "windows/x86/zip"], ["tool_linux_armv7.tar.gz", "linux/arm32/tar"],
      ["SHA256SUMS", "//controlesom"], ["app.dmg.sha256", "//controlesom"], ["app.deb.sig", "//handtekening"], ["source.tar.gz", "//tar"], ["README.txt", "//overig"],
      ["tool_linux_armv6l.tar.gz", "linux/arm32/tar"], ["tool_Linux_ppc64le.tar.gz", "linux/anders/tar"], ["tool-win32.zip", "windows//zip"],
    ];
    for (const [n, want] of cases) expect(t(n), n).toBe(want);
  });

  it("kiest het juiste bestand en nooit een andere processor", () => {
    const a = ["App-1.0-x64.msi", "App-Setup-1.0-x64.exe", "App-1.0-arm64.msi", "App-1.0-universal.dmg", "App-1.0.AppImage", "app_1.0_amd64.deb", "app_1.0_arm64.deb", "app-1.0-x86_64.rpm", "SHA256SUMS", "app-1.0-src.tar.gz"].map((n) => asset(n, 1000));
    const k = (os: string, arch: string) => kies(a, os, arch)?.[0].naam ?? null;
    expect(k("windows", "x64")).toBe("App-1.0-x64.msi");
    expect(k("windows", "arm64")).toBe("App-1.0-arm64.msi");
    expect(k("macos", "arm64")).toBe("App-1.0-universal.dmg");
    expect(k("linux", "x64")).toBe("app_1.0_amd64.deb");
    expect(k("linux", "")).toBeNull();
    expect(kies([asset("App-1.0-arm64.dmg", 1)], "macos", "x64")).toBeNull();
    const vreemd = ["tool_Linux_x86_64.tar.gz", "tool_Linux_ppc64le.tar.gz", "tool_Linux_s390x.tar.gz", "tool_linux_riscv64.tar.gz"].map((n) => asset(n, 1));
    expect(kies(vreemd, "linux", "arm64")).toBeNull();
    expect(kies([asset("App-x86.msi", 1), asset("App-x64-setup.exe", 1)], "windows", "x64")?.[0].naam).toBe("App-x64-setup.exe");
    expect(kies([asset("App-1.0.AppImage", 1), asset("app_1.0_arm64.deb", 1)], "linux", "x64")).toEqual([expect.objectContaining({ naam: "App-1.0.AppImage" }), false]);
    expect(grootteTekst(734_003_200)).toBe("700,0 MB");
    expect(grootteTekst(0)).toBe("grootte onbekend");
  });

  it("kaart: controlesom alleen van het gekozen bestand, nieuwere versie en ongeldige datum eerlijk", () => {
    const now = new Date("2026-12-16T12:00:00Z");
    const repo: GithubRepo = { full_name: "acme/tool", description: "", stars: 5000, forks: 0, open_issues: 0, language: "", license: "MIT", pushed_at: "2026-12-01T00:00:00Z", archived: false, default_branch: "main", url: "" };
    const rel = (tag: string, namen: string[]): GithubRelease => ({ tag, naam: tag, gepubliceerd: "2026-11-20T10:00:00Z", url: "", voorlopig: false, assets: namen.map((n) => asset(n, 1000)) });
    let k = beoordeel(repo, "acme", "Organization", "MIT", [rel("v1", ["app_1.0_amd64.deb", "app-1.0-universal.dmg", "app-1.0-universal.dmg.sha256", "app-1.0-universal.dmg.sig"])], "linux", "x64", now);
    expect(k.waarschuwingen.map((w) => w.code)).toEqual(["geen_controlesom", "geen_handtekening"]);
    expect(k.ondertekening).not.toMatch(/Windows/);
    k = beoordeel(repo, "acme", "Organization", "MIT", [rel("v2.0", ["app-2.0-x64.msi"]), rel("v1.0", ["app_1.0_amd64.deb", "SHA256SUMS", "app_1.0_amd64.deb.sig"])], "linux", "x64", now);
    expect(k.release?.tag).toBe("v1.0");
    expect(k.waarschuwingen.map((w) => w.code)).toEqual(["nieuwere_versie"]);
    k = beoordeel({ ...repo, pushed_at: "geen datum" }, "acme", "Organization", "MIT", [], "linux", "x64", now);
    expect(k.waarschuwingen.map((w) => w.tekst)).toContain("Wanneer dit voor het laatst is bijgewerkt, is onbekend.");
  });
});
