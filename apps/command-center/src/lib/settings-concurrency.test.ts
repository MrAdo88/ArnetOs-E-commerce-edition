import { expect, it } from "vitest";
import { createMockBackend } from "./mock";

it("weigert oude volledige instellingen en patches zonder nieuwere waarden te verliezen", async () => {
  const backend = createMockBackend();
  const stale = await backend.getSettings();
  await backend.patchSettings({ revision: stale.revision ?? "", company_name: "Ander venster" });
  await expect(backend.saveSettings({ ...stale, simple_view: true })).rejects.toContain("intussen");
  await expect(backend.patchSettings({ revision: stale.revision ?? "", simple_view: true })).rejects.toContain("intussen");
  const current = await backend.getSettings();
  expect(current.company_name).toBe("Ander venster");
  expect(current.simple_view).toBe(stale.simple_view);
  await backend.patchSettings({ revision: current.revision, simple_view: !current.simple_view });
  expect((await backend.getSettings()).company_name).toBe("Ander venster");
});
