import { describe, expect, it } from "vitest";
import { workProgress } from "./AgentAvatar";
import type { WorkItem, WorkState } from "../lib/types";

function item(id: number, state: WorkState, parent_id: number | null = null): WorkItem {
  return { id, state, parent_id, root_id: parent_id ?? id } as WorkItem;
}

describe("workProgress: parent verification gate", () => {
  it("does not claim 100% while the parent is still running", () => {
    const root = item(1, "RUNNING");
    expect(workProgress(root, [root, item(2, "COMPLETED", 1), item(3, "COMPLETED", 1)])).toBe(99);
  });

  it("does not claim 100% while the parent is verifying or awaiting approval", () => {
    for (const state of ["VERIFYING", "APPROVAL_REQUIRED", "BLOCKED"] as WorkState[]) {
      const root = item(1, state);
      expect(workProgress(root, [root, item(2, "COMPLETED", 1)])).toBe(99);
    }
  });

  it("reports 100% only when the parent and all children are completed", () => {
    const root = item(1, "COMPLETED");
    expect(workProgress(root, [root, item(2, "COMPLETED", 1), item(3, "COMPLETED", 1)])).toBe(100);
  });

  it("does not mask unfinished or failed children even if the parent is completed", () => {
    const root = item(1, "COMPLETED");
    expect(workProgress(root, [root, item(2, "COMPLETED", 1), item(3, "FAILED", 1)])).toBe(50);
  });

  it("preserves measurable partial progress", () => {
    const root = item(1, "RUNNING");
    expect(workProgress(root, [root, item(2, "COMPLETED", 1), item(3, "QUEUED", 1)])).toBe(50);
  });

  it("never rounds up to 100% while a child is still open or failed", () => {
    const root = item(1, "COMPLETED");
    const children = Array.from({ length: 199 }, (_, i) => item(i + 2, "COMPLETED", 1));
    expect(workProgress(root, [root, ...children, item(500, "FAILED", 1)])).toBe(99);
  });

  it("shows unknown for work without children until it is completed", () => {
    expect(workProgress(item(1, "QUEUED"), [])).toBeNull();
    expect(workProgress(item(1, "COMPLETED"), [])).toBe(100);
  });
});
