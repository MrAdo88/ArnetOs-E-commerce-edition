import { describe, expect, it } from "vitest";
import { evalTerms } from "./mock";

describe("evalTerms", () => {
  it("houdt een bedrag met komma heel, zoals de Rust-kant", () => {
    expect(evalTerms("4,50")).toEqual(["4,50"]);
    expect(evalTerms("€49,95, ErgoDesk\nverzendkosten,btw")).toEqual(["€49,95", "ErgoDesk", "verzendkosten", "btw"]);
    expect(evalTerms("1.234,56")).toEqual(["1.234,56"]);
    expect(evalTerms(" , \n")).toEqual([]);
  });
});
