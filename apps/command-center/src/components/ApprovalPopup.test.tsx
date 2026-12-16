import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { ApprovalPopup } from "./ApprovalPopup";
import type { Approval } from "../lib/types";

const decideApproval = vi.fn(async (id: number) => ({ ...base, id, status: "goedgekeurd" }));
const base = {
  id: 55, task_id: 1, agent_id: "creative", agent_name: "Creative Director", kind: "actie", title: "Antigravity bedienen", detail: "3 stappen",
  amount_cents: null, platform: null, platform_label: null, status: "wacht", reason: null, created_at: "2026-12-13T01:49:32Z",
  decided_at: null, decided_by: null, executed_at: null, demo: false, hele_opdracht: true,
} as Approval;
let waiting: Approval[] = [base];
vi.mock("../App", () => ({
  useApp: () => ({ backend: { decideApproval }, page: "home", stop: null, navigate: vi.fn(), onChange: vi.fn(), waitingApprovals: waiting, pendingApprovals: 1 }),
}));

afterEach(() => {
  cleanup();
  decideApproval.mockClear();
  waiting = [base];
});

describe("één goedkeuring per opdracht", () => {
  it("de grote knop geldt voor de hele opdracht, de tweede alleen voor deze stap", async () => {
    render(<ApprovalPopup requestedId={null} onClearRequest={() => undefined} />);
    fireEvent.click(screen.getByRole("button", { name: "Hele opdracht goedkeuren" }));
    await waitFor(() => expect(decideApproval).toHaveBeenLastCalledWith(55, true));
    await waitFor(() => expect(screen.getByRole("button", { name: "Alleen deze stap" })).toHaveProperty("disabled", false));
    fireEvent.click(screen.getByRole("button", { name: "Alleen deze stap" }));
    await waitFor(() => expect(decideApproval).toHaveBeenLastCalledWith(55, true, null, null, true));
  });
  it("andere goedkeuringen (geld, versturen) houden gewoon Goedkeuren", () => {
    waiting = [{ ...base, hele_opdracht: false }];
    render(<ApprovalPopup requestedId={null} onClearRequest={() => undefined} />);
    expect(screen.getByRole("button", { name: "Goedkeuren" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Alleen deze stap" })).toBeNull();
  });
});
