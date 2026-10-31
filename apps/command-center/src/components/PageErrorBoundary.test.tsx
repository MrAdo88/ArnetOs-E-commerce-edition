import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { PageErrorBoundary } from "./PageErrorBoundary";

afterEach(() => vi.restoreAllMocks());

it("een kapotte pagina toont herstel zonder de hele app te laten verdwijnen", () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  let fail = true;
  function Content() {
    if (fail) throw new Error("test paginafout");
    return <p>Pagina hersteld</p>;
  }
  render(
    <PageErrorBoundary>
      <Content />
    </PageErrorBoundary>,
  );
  expect(screen.getByRole("alert", { name: "Paginafout" })).toBeTruthy();
  fail = false;
  fireEvent.click(screen.getByRole("button", { name: "Pagina opnieuw proberen" }));
  expect(screen.getByText("Pagina hersteld")).toBeTruthy();
});
