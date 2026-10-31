import { expect, it } from "vitest";
import { createMockBackend } from "../lib/mock";
import { mergeSettingsDraft } from "./SettingsPage";

it("bewaart onopgeslagen invoer bij een onafhankelijke instellingenwijziging", async () => {
  const backend = createMockBackend();
  const baseline = await backend.getSettings();
  const draft = { ...baseline, company_name: "Nog niet opgeslagen" };
  const latest = { ...baseline, microsoft_client_id: "12345678-abcd-1234-abcd-1234567890ab" };

  const merged = mergeSettingsDraft(baseline, draft, latest);
  expect(merged?.company_name).toBe("Nog niet opgeslagen");
  expect(merged?.microsoft_client_id).toBe("12345678-abcd-1234-abcd-1234567890ab");
  expect(mergeSettingsDraft(null, null, latest)).toEqual(latest);
});
