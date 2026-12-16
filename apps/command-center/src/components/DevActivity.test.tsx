import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { createMockBackend } from "../lib/api";
import { buildDevActivity, devSoort, devUitkomst, devWat, isDevTool } from "../lib/devActivity";
import type { DevActivity as Data, WorkItem, WorkStep } from "../lib/types";
import { DevActivity } from "./DevActivity";

afterEach(cleanup);

const item = (id: number, state: string, title = "Optellen klopt niet"): WorkItem =>
  ({ id, parent_id: null, root_id: id, agent_id: "eng_qa", agent_name: "QA- en testspecialist", task_id: null, title, description: "", required_outputs: "", acceptance_criteria: "", priority: 2, state, depends_on: [], permissions: {}, attempts: 0, max_attempts: 3, steps_used: 0, result: null, evidence: [], next_action: "", approval_id: null, created_by: "gebruiker", created_at: "2026-11-18T10:00:00Z", updated_at: "2026-11-18T10:00:00Z" }) as unknown as WorkItem;
const step = (id: number, kind: string, tool: string, input: string, output: string, ok = true): WorkStep => ({ id, at: `2026-11-18T10:0${id}:00Z`, kind, tool, input, output, ok, provider: "", model: "" });

describe("Ontwikkelactiviteit (B167): regels gelijk aan de kern", () => {
  it("soorten, omschrijving en uitkomst", () => {
    expect(devSoort("gereedschap", "github.zoeken", true)).toBe("onderzoek");
    expect(devSoort("gereedschap", "github.commits", true)).toBe("repository");
    expect(devSoort("gereedschap", "kopie.testen", true)).toBe("test");
    expect(devSoort("goedkeuring", "kopie.testen", true)).toBe("akkoord");
    expect(devSoort("fout", "kopie.lezen", false)).toBe("fout");
    expect(devWat('{"project": "winkel", "pad": "src/lib.rs"}')).toBe("winkel: src/lib.rs");
    expect(devWat('{"tekst": "ghp_abcdefghijklmnopqrstuvwxyz0123456789"}')).toBe("");
    expect(devUitkomst("[Inhoud van GitHub]\n- a/b ★5")).toBe("- a/b ★5");
    expect(isDevTool("web.zoeken") && !isDevTool("web.lezen") && !isDevTool("groei.plan")).toBe(true);
  });

  it("alleen ontwikkelstappen, met herstelpoging en wacht op akkoord", () => {
    const steps = new Map<number, WorkStep[]>([
      [1, [step(1, "gereedschap", "kopie.maken", '{"project": "rekenen"}', "Werkkopie gemaakt"), step(2, "fout", "kopie.vervangen", '{"project": "rekenen"}', "staat niet", false), step(3, "gereedschap", "kopie.vervangen", '{"project": "rekenen"}', "Vervangen"), step(4, "goedkeuring", "kopie.testen", "{}", "Wacht op jouw goedkeuring")]],
      [2, [step(5, "gereedschap", "groei.plan", "{}", "plan")]],
    ]);
    const d = buildDevActivity([item(1, "APPROVAL_REQUIRED"), item(2, "RUNNING", "Campagne")], steps);
    expect(d.stappen.map((s) => s.soort)).toEqual(["akkoord", "wijziging", "fout", "wijziging"]);
    expect(d.stappen[1].herstel).toBe(true);
    expect(d.actief).toHaveLength(1);
    expect(d.wacht_op_akkoord).toBe(1);
    expect(buildDevActivity([], new Map())).toEqual({ stappen: [], actief: [], werkkopieen: [], downloads: [], vaardigheden: [], wacht_op_akkoord: 0, downloads_bezig: [] });
  });
});

describe("Ontwikkelactiviteit in de rechterbalk", () => {
  it("zonder ontwikkelwerk zegt het dat eerlijk (niets verzonnen)", async () => {
    render(<DevActivity backend={createMockBackend()} interval={20} />);
    expect(await screen.findByText(/Nog geen ontwikkelwerk/)).toBeTruthy();
  });

  it("toont echte stappen, downloads en vaardigheden; uitzetten gaat via de kern", async () => {
    let data: Data = {
      stappen: [
        { item_id: 1, titel: "Optellen klopt niet", agent: "QA- en testspecialist", tool: "kopie.testen", soort: "test", wat: "rekenen", ok: true, herstel: false, uitkomst: "cargo test: GESLAAGD (1 s)", at: "2026-11-18T10:05:00Z" },
        { item_id: 1, titel: "Optellen klopt niet", agent: "QA- en testspecialist", tool: "kopie.vervangen", soort: "wijziging", wat: "rekenen: src/lib.rs", ok: true, herstel: true, uitkomst: "Vervangen in de werkkopie: src/lib.rs", at: "2026-11-18T10:04:00Z" },
      ],
      actief: [{ id: 1, titel: "Optellen klopt niet", agent: "QA- en testspecialist", state: "APPROVAL_REQUIRED", laatste: "kopie.testen" }],
      werkkopieen: ["rekenen-w1"],
      downloads: [{ project: "gh-a-b-abc1234", repo: "a/b", licentie: "", opgehaald: "2026-11-18T10:00:00Z" }],
      vaardigheden: [{ naam: "repo_vergelijken", versie: 1, status: "actief", uitslag: "GESLAAGD" }],
      wacht_op_akkoord: 1,
      downloads_bezig: [{ repo: "c/groot", ontvangen: 10485760, totaal: 41943040, sinds: "2026-11-19T10:00:00Z" }],
    };
    const calls: string[] = [];
    const backend = {
      ...createMockBackend(),
      devActivity: async () => data,
      skillDeactivate: async (naam: string) => {
        calls.push(naam);
        data = { ...data, vaardigheden: [{ ...data.vaardigheden[0], status: "uit" }] };
        return `Vaardigheid "${naam}" staat uit`;
      },
    };
    render(<DevActivity backend={backend} interval={1000} />);
    const box = await screen.findByRole("region", { name: "Ontwikkeling" });
    await waitFor(() => expect(box.textContent).toContain("Test geslaagd"));
    expect(box.textContent).toContain("1 wacht op akkoord");
    expect(box.textContent).toContain("herstelpoging");
    expect(box.textContent).toContain("rekenen: src/lib.rs");
    expect(box.textContent).toContain("geen licentie");
    expect(box.textContent).toContain("c/groot: 10.0 MB van 40.0 MB (25%)");
    fireEvent.click(screen.getByRole("button", { name: "Vaardigheid repo_vergelijken uitzetten" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toContain("staat uit"));
    expect(calls).toEqual(["repo_vergelijken"]);
    await waitFor(() => expect(screen.queryByRole("button", { name: /uitzetten/ })).toBeNull());
  });

  it("B536: een geleerde onderzoeksaanpak van ARIA zet je met één klik aan; andere vaardigheden niet hier", async () => {
    let data: Data = {
      stappen: [],
      actief: [],
      werkkopieen: [],
      downloads: [],
      vaardigheden: [
        { naam: "onderzoek-inwoners-gemeente-utrecht", versie: 1, status: "geslaagd", uitslag: "GESLAAGD: Bewezen met 3 bronnen van 2 websites (B535), na 2 rondes" },
        { naam: "repo_vergelijken", versie: 1, status: "geslaagd", uitslag: "GESLAAGD" },
      ],
      wacht_op_akkoord: 0,
      downloads_bezig: [],
    };
    const calls: string[] = [];
    const backend = {
      ...createMockBackend(),
      devActivity: async () => data,
      skillActivate: async (naam: string) => {
        calls.push(naam);
        data = { ...data, vaardigheden: [{ ...data.vaardigheden[0], status: "actief" }, data.vaardigheden[1]] };
        return `Vaardigheid "${naam}" versie 1 is actief`;
      },
    };
    render(<DevActivity backend={backend} interval={1000} />);
    fireEvent.click(await screen.findByRole("button", { name: "Aanpak onderzoek-inwoners-gemeente-utrecht activeren" }));
    await waitFor(() => expect(screen.getByRole("status").textContent).toContain("is actief"));
    expect(calls).toEqual(["onderzoek-inwoners-gemeente-utrecht"]);
    expect(screen.queryByRole("button", { name: "Aanpak repo_vergelijken activeren" })).toBeNull();
    await waitFor(() => expect(screen.getByRole("button", { name: "Vaardigheid onderzoek-inwoners-gemeente-utrecht uitzetten" })).toBeTruthy());
  });
});
