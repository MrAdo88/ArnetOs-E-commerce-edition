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

it("bewaart een conflicterende versie zodat een gelijktijdige wijziging niet wordt overschreven", async () => {
  const backend = createMockBackend();
  const baseline = { ...(await backend.getSettings()), revision: "oude-versie" };
  const draft = { ...baseline, company_name: "Mijn invoer" };
  const latest = { ...baseline, revision: "nieuwe-versie", company_name: "Ander proces" };
  const merged = mergeSettingsDraft(baseline, draft, latest);
  expect(merged?.company_name).toBe("Mijn invoer");
  expect(merged?.revision).toBe("oude-versie");
  expect(mergeSettingsDraft(baseline, draft, { ...latest, company_name: draft.company_name })?.revision).toBe("nieuwe-versie");
});

it("houdt een bestaand conflict vast bij volgende verversingen", async () => {
  const baseline = { ...(await createMockBackend().getSettings()), revision: "v1" };
  const draft = { ...baseline, company_name: "Lokale invoer" };
  const first = { ...baseline, revision: "v2", company_name: "Ander venster" };
  const conflicted = mergeSettingsDraft(baseline, draft, first);
  const second = { ...first, revision: "v3", simple_view: !first.simple_view };
  const refreshed = mergeSettingsDraft(first, conflicted, second);
  expect(refreshed?.revision).toBe("v1");
  expect(refreshed?.company_name).toBe("Lokale invoer");
  expect(refreshed?.simple_view).toBe(second.simple_view);
});

