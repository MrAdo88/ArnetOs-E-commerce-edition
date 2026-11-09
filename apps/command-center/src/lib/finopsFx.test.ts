import { describe, expect, it } from "vitest";
import { parseFxRatePpm } from "./finopsFx";

describe("FinOps: exact EUR/USD input, no silent rounding", () => {
  it.each<[string, number]>([
    ["0,92", 920_000],
    ["0.912345", 912_345],
    ["0,1", 100_000],
    ["0.100000", 100_000],
    ["3", 3_000_000],
    ["3,000000", 3_000_000],
    [" 1,25 ", 1_250_000],
    ["1", 1_000_000],
    ["0,900000", 900_000],
  ])("parses %s to exactly %i parts per million", (input, ppm) => {
    expect(parseFxRatePpm(input)).toBe(ppm);
  });

  it.each([
    "", " ", "0", "0,099999", "3,000001", "1e0", "1,2345678",
    "1,2.3", "1,2,3", "NaN", "Infinity", "-1", "+1",
    "1.", ".5", "1 000", "1_000", "10000000000000000000000000000",
    "0,000001",
  ])("rejects %s without rounding or accepting ambiguous formats", (input) => {
    expect(parseFxRatePpm(input)).toBeUndefined();
  });
});
