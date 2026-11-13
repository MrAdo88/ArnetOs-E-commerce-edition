import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";

// Render the real FinOps panels with a controlled native-backend contract.
// No real credentials, network or paid provider calls are used by these tests.
const context = vi.hoisted(() => ({ backend: {} as Record<string, unknown> }));
vi.mock("../App", () => ({ useApp: () => context }));

import {
  FinopsAccountCostAudit, FinopsControls, FinopsIntegrityAudit, FinopsReconciliation,
} from "./AiConnect";

beforeEach(() => { context.backend = {}; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe("C7 FinOps user acceptance: explicit approvals and fail-closed UI", () => {
  it("never saves budgets automatically; rejects invalid money and saves only explicit zero cap", async () => {
    const save = vi.fn().mockResolvedValue({ cents_per_request: 0, cents_per_day: 200, cents_per_month: null });
    context.backend = {
      finopsPolicy: vi.fn().mockResolvedValue({ cents_per_request: null, cents_per_day: 200, cents_per_month: null }),
      finopsPending: vi.fn().mockResolvedValue([
        { id: 7, agent_id: "ceo", day: "2026-11-04", provider: "openrouter", model: "vendor/a",
          reserved_millicents: 500, status: "uncertain" },
      ]),
      finopsPolicySave: save,
      finopsOpenrouterPrice: vi.fn(),
    };
    const view = within(render(<FinopsControls />).container);
    expect(await view.findByText("Onzeker: afrekenen vereist")).toBeTruthy();
    expect(save).not.toHaveBeenCalled();
    fireEvent.change(view.getByLabelText("Maximaal per AI-aanroep (€)"), { target: { value: "-1,00" } });
    fireEvent.click(view.getByRole("button", { name: "Budget opslaan" }));
    expect(save).not.toHaveBeenCalled();
    expect(await view.findByText(/Gebruik geldige eurobedragen/)).toBeTruthy();
    fireEvent.change(view.getByLabelText("Maximaal per AI-aanroep (€)"), { target: { value: "0,00" } });
    expect(save).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("button", { name: "Budget opslaan" }));
    await waitFor(() => expect(save).toHaveBeenCalledTimes(1));
    expect(save).toHaveBeenCalledWith({
      cents_per_request: 0, cents_per_day: 200, cents_per_month: null,
    });
  });

  it("does not verify a provider receipt or settle EUR without a direct user action", async () => {
    const verify = vi.fn().mockResolvedValue({
      reservation_id: 7, provider_request_id: "gen-7", status: "verified_usd",
    });
    const approve = vi.fn().mockResolvedValue({ settled_eur_millicents: 135 });
    let receiptStatus: "verified_usd" | null = null;
    const row = () => [{
      reservation_id: 7, agent_id: "ceo", day: "2026-11-04", model: "vendor/a",
      reservation_status: "uncertain", provider_request_id: "gen-7", reserved_millicents: 200,
      receipt_status: receiptStatus, billed_microusd: receiptStatus ? 1500 : null,
      verified_at: receiptStatus ? "2026-11-04T00:00:00Z" : null, settled_eur_millicents: null,
    }];
    context.backend = {
      finopsReconcileCandidates: vi.fn(async () => row()),
      finopsVerifyOpenrouter: vi.fn(async (id: number) => {
        receiptStatus = "verified_usd";
        return verify(id);
      }),
      finopsApproveEurConversion: approve,
    };
    const view = within(render(<FinopsReconciliation />).container);
    await view.findByText("gen-7");
    expect(verify).not.toHaveBeenCalled();
    expect(approve).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("button", { name: "Bij provider verifiëren" }));
    await waitFor(() => expect(verify).toHaveBeenCalledWith(7));
    const button = await view.findByRole("button", { name: "EUR-bedrag bevestigen" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    fireEvent.change(view.getByLabelText("Koersbron en datum"), { target: { value: "ECB 2026-11-04" } });
    fireEvent.click(view.getByRole("checkbox", { name: /verzoek 7/ }));
    expect((button as HTMLButtonElement).disabled).toBe(false);
    fireEvent.change(view.getByLabelText("EUR per USD koers"), { target: { value: "0,92" } });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    expect(approve).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("checkbox", { name: /verzoek 7/ }));
    fireEvent.click(button);
    await waitFor(() => expect(approve).toHaveBeenCalledWith(7, 920000, "ECB 2026-11-04"));
  });

  it("rejects ambiguous or overprecise FX input before a verified receipt is settled", async () => {
    const approve = vi.fn().mockResolvedValue({ settled_eur_millicents: 912 });
    context.backend = {
      finopsReconcileCandidates: vi.fn().mockResolvedValue([{
        reservation_id: 42, agent_id: "ceo", day: "2026-11-04", model: "vendor/a",
        reservation_status: "uncertain", provider_request_id: "gen-42",
        reserved_millicents: 1000, receipt_status: "verified_usd",
        billed_microusd: 1000000, verified_at: "2026-11-04", settled_eur_millicents: null,
      }]),
      finopsVerifyOpenrouter: vi.fn(),
      finopsApproveEurConversion: approve,
    };
    const view = within(render(<FinopsReconciliation />).container);
    await view.findByText("gen-42");
    const rate = view.getByLabelText("EUR per USD koers");
    const checkbox = view.getByRole("checkbox", { name: /verzoek 42/ });
    const button = view.getByRole("button", { name: "EUR-bedrag bevestigen" });
    fireEvent.change(view.getByLabelText("Koersbron en datum"), { target: { value: "ECB 2026-11-04" } });
    for (const invalid of ["1e0", "0,9123456", "0,9.0", "3,000001"]) {
      fireEvent.change(rate, { target: { value: invalid } });
      fireEvent.click(checkbox);
      fireEvent.click(button);
      expect(approve).not.toHaveBeenCalled();
      expect(view.getByText(/maximaal zes decimalen/)).toBeTruthy();
    }
    fireEvent.change(rate, { target: { value: "0,912345" } });
    fireEvent.click(checkbox);
    fireEvent.click(button);
    await waitFor(() => expect(approve).toHaveBeenCalledWith(42, 912345, "ECB 2026-11-04"));
  });

  it("ties each final EUR confirmation to one specific verified generation", async () => {
    const approve = vi.fn().mockResolvedValue({ settled_eur_millicents: 2 });
    context.backend = {
      finopsReconcileCandidates: vi.fn().mockResolvedValue(
        [7, 8].map((id) => ({
          reservation_id: id, agent_id: "ceo", day: "2026-11-04", model: "vendor/a",
          reservation_status: "uncertain", provider_request_id: `gen-${id}`,
          reserved_millicents: 10, receipt_status: "verified_usd",
          billed_microusd: 2000, verified_at: "2026-11-04", settled_eur_millicents: null,
        })),
      ),
      finopsVerifyOpenrouter: vi.fn(),
      finopsApproveEurConversion: approve,
    };
    const view = within(render(<FinopsReconciliation />).container);
    const confirms = await view.findAllByRole("button", { name: "EUR-bedrag bevestigen" });
    fireEvent.change(view.getByLabelText("Koersbron en datum"), { target: { value: "ECB 2026-11-04" } });
    fireEvent.click(view.getByRole("checkbox", { name: /verzoek 7/ }));
    expect((confirms[0] as HTMLButtonElement).disabled).toBe(false);
    expect((confirms[1] as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(view.getByRole("checkbox", { name: /verzoek 8/ }));
    expect((confirms[0] as HTMLButtonElement).disabled).toBe(true);
    expect((confirms[1] as HTMLButtonElement).disabled).toBe(false);
    expect(approve).not.toHaveBeenCalled();
  });

  it("never fetches organization bills or writes EUR budgets without explicit provider/day click", async () => {
    const snapshots = vi.fn().mockResolvedValue([]);
    const capture = vi.fn().mockResolvedValue({
      snapshot: { id: 1, provider: "openai", utc_day: "2026-11-03",
        amount_microusd: 60000, source_refreshed_at: "not_provided", coverage: "unknown",
        source: "official", captured_at: "2026-11-04", revision_detected: false },
      previously_reported_microusd: null, delta_microusd: null, stored_new: true,
    });
    const approve = vi.fn();
    context.backend = { finopsAccountSnapshots: snapshots, finopsCaptureAccountDay: capture, finopsApproveEurConversion: approve };
    const view = within(render(<FinopsAccountCostAudit />).container);
    await view.findByText("Nog geen organisatiekostenrapporten opgeslagen.");
    expect(capture).not.toHaveBeenCalled();
    expect(approve).not.toHaveBeenCalled();
    fireEvent.change(view.getByLabelText("UTC-datum van het rapport"), { target: { value: "2026-11-03" } });
    fireEvent.click(view.getByRole("button", { name: "Officieel kostenrapport ophalen" }));
    await waitFor(() => expect(capture).toHaveBeenCalledWith("openai", "2026-11-03"));
    expect(approve).not.toHaveBeenCalled();
    expect(await view.findByText(/Geen EUR-budgetten gewijzigd/)).toBeTruthy();
  });

  it("shows a local audit as NOT a production gate and never invokes it automatically", async () => {
    const audit = vi.fn().mockResolvedValue({
      checked_at: "2026-11-04T12:00:00Z", scope: "local_sqlite_only",
      ledger_state: "no_local_discrepancies", release_gate: "native_and_real_provider_acceptance_required",
      blockers: [], warnings: [{
        code: "no_global_money_limit", count: 1, severity: "warning",
        explanation: "Geen limiet", next_action: "Stel budget in",
      }],
    });
    context.backend = { finopsIntegrityAudit: audit };
    const view = within(render(<FinopsIntegrityAudit />).container);
    expect(audit).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("button", { name: "Lokale kostenintegriteit controleren" }));
    await waitFor(() => expect(audit).toHaveBeenCalledTimes(1));
    expect(view.getByText(/Geen inconsistenties gevonden in de gecontroleerde lokale database/)).toBeTruthy();
    expect(view.getByText(/geen productie-PASS/)).toBeTruthy();
    expect(view.getByText(/× — Geen limiet/)).toBeTruthy();
  });

  it("fails closed on native backend audit errors; no fabricated green result", async () => {
    context.backend = { finopsIntegrityAudit: vi.fn().mockRejectedValue(new Error("Native database niet beschikbaar")) };
    const view = within(render(<FinopsIntegrityAudit />).container);
    fireEvent.click(view.getByRole("button", { name: "Lokale kostenintegriteit controleren" }));
    await view.findByRole("alert");
    expect(view.getByRole("alert").textContent).toContain("Native database niet beschikbaar");
    expect(view.queryByText(/Geen inconsistenties gevonden/)).toBeNull();
  });
});
