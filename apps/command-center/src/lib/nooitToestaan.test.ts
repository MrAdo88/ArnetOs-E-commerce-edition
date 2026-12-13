import { describe, expect, it } from "vitest";
import { magToestaan } from "./nooitToestaan";

// Zelfde gevallen als `b467_terminals_en_arnet_worden_nooit_toegestaan` in desktop_apps.rs.
describe("B467: terminals en ARNET niet toestaan", () => {
  it("houdt terminals, ARNET en de register-editor buiten de lijst", () => {
    for (const n of ["Command Prompt", "Developer Command Prompt for VS 2022", "Windows PowerShell", "Developer PowerShell for VS 2022", "Windows Terminal", "Terminal", "Git Bash", "cmd", "Ubuntu", "WSL", "ARNET Desktop", "Register-editor", "Registry Editor", "xterm", "Konsole", "GNOME Terminal"]) {
      expect(magToestaan(n), n).toBe(false);
    }
    for (const n of ["Notepad++", "Word", "Google Chrome", "Blender 5.3", "Visual Studio Code", "Excel", "Meshy", "Kladblok", "Steam", "Garnet", "Kittyhawk"]) {
      expect(magToestaan(n), n).toBe(true);
    }
  });
});
