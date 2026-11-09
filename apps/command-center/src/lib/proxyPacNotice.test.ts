import { expect, it } from "vitest";
import { proxyPacNotice } from "./proxyPacNotice";

it("verbergt PAC-adressen met wachtwoorden, tokens en lokale paden in de instellingen", () => {
  expect(proxyPacNotice(null)).toBe("");
  expect(proxyPacNotice(undefined)).toBe("");
  expect(proxyPacNotice("")).toBe("");
  for (const pac of [
    "https://user:password@proxy.example/proxy.pac?token=secret123",
    "http://wpad.example/secret-path.pac?api_key=private",
    "file:///home/private/pac.js",
  ]) {
    const notice = proxyPacNotice(pac);
    expect(notice).toContain("automatisch configuratiebestand");
    expect(notice).toContain("afgeschermd");
    expect(notice).not.toContain(pac);
    for (const secret of ["password", "secret123", "api_key", "private", "proxy.pac", "pac.js"]) {
      expect(notice).not.toContain(secret);
    }
  }
});
