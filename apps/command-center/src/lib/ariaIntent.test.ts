import { describe, expect, it } from "vitest";
import { classifyReply, normalize, TEST_ANDERS, TEST_JA, TEST_NEE } from "./ariaIntent";

describe("ARIA begrijpt ja en nee in context (B211)", () => {
  it("ja, nee en twijfel in drie talen (zelfde zinnen als intentie.rs)", () => {
    for (const t of TEST_JA) expect(classifyReply(t), t).toBe("ja");
    for (const t of TEST_NEE) expect(classifyReply(t), t).toBe("nee");
    for (const t of TEST_ANDERS) expect(classifyReply(t), t).toBe("anders");
  });
  it("schrijfwijzen worden gelijkgetrokken", () => {
    expect(normalize("Oké!!  Doe   maar.")).toBe("ok doe maar");
    expect(normalize("Jaaaa")).toBe("ja");
    expect(normalize("Neeee")).toBe("nee");
    expect(normalize("Yeah")).toBe("yes");
  });
});
