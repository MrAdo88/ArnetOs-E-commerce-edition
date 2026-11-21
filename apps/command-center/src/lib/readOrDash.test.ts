import { expect, it } from "vitest";
import { NOT_READ, readOrDash } from "./rules";

it("niet gelezen is geen 0: een streepje zolang de koppeling nog nooit iets heeft opgehaald", () => {
  expect(readOrDash(false, () => "€ 0,00")).toBe(NOT_READ);
  expect(readOrDash(false, () => "0")).not.toBe("0");
  expect(readOrDash(true, () => "€ 0,00")).toBe("€ 0,00");
  expect(readOrDash(true, () => "12")).toBe("12");
});
