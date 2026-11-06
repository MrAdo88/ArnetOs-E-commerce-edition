import { afterEach, expect, it } from "vitest";
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { groupOf, PAGES, type Page } from "../lib/navigatie";

afterEach(() => { cleanup(); localStorage.clear(); });

function navigate(container: HTMLElement, label: string) {
  const view = within(container);
  if (label === "Instellingen") {
    fireEvent.click(within(container.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    // Instellingen opent met tegels (B96); bedrijfsgegevens staan onder Apps & Accounts.
    fireEvent.click(within(container).getByRole("button", { name: /^Apps & Accounts/ }));
    return;
  }
  const menu = within(view.getByRole("navigation", { name: "Hoofdmenu" }));
  const direct = menu.queryAllByRole("button", { name: label });
  if (direct.length) { fireEvent.click(direct[0]); return; }
  const page = (Object.keys(PAGES) as Page[]).find((key) => PAGES[key].label === label)!;
  fireEvent.click(menu.getByRole("button", { name: groupOf(page).label }));
  fireEvent.click(menu.getByRole("button", { name: label }));
}

it("twee gerenderde appvensters delen opslag en weigeren een verouderde wijziging", async () => {
  // Eén gedeelde demo-opslag, twee onafhankelijke React-apps met hun eigen gelezen versie.
  // Dit is een interfacetest, geen vervanging voor native WebView-/procestests.
  const backend = createMockBackend();
  const first = render(<App backend={backend} />);
  const second = render(<App backend={backend} />);
  const a = within(first.container);
  const b = within(second.container);
  await a.findByText("Systeemstatus");
  await b.findByText("Systeemstatus");
  navigate(first.container, "Instellingen");
  navigate(second.container, "Instellingen");
  const companyA = await a.findByLabelText("Bedrijfsnaam");
  const companyB = await b.findByLabelText("Bedrijfsnaam");
  fireEvent.change(companyA, { target: { value: "Venster A" } });
  fireEvent.click(a.getByRole("button", { name: "Instellingen opslaan" }));
  await a.findByText(/Opgeslagen/);
  fireEvent.change(companyB, { target: { value: "Oude invoer van B" } });
  fireEvent.click(b.getByRole("button", { name: "Instellingen opslaan" }));
  await b.findByText(/Instellingen zijn intussen/);
  expect((await backend.getSettings()).company_name).toBe("Venster A");
  expect((companyB as HTMLInputElement).value).toBe("Oude invoer van B");
  expect(b.getByText(/Je niet-opgeslagen invoer vervalt/)).toBeTruthy();
  fireEvent.click(b.getByRole("button", { name: "Instellingen opnieuw laden" }));
  await b.findByText(/Actuele instellingen geladen/);
  expect((companyB as HTMLInputElement).value).toBe("Venster A");
  fireEvent.change(companyB, { target: { value: "Bewuste nieuwe invoer B" } });
  fireEvent.click(b.getByRole("button", { name: "Instellingen opslaan" }));
  await b.findByText(/Opgeslagen/);
  expect((await backend.getSettings()).company_name).toBe("Bewuste nieuwe invoer B");
});

it("bewaart nieuwe invoer tijdens een eigen trage opslag zonder vals conflict", async () => {
  const backend = createMockBackend();
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  const patch = backend.patchSettings.bind(backend);
  backend.patchSettings = async (changes) => { const result = await patch(changes); await gate; return result; };
  const app = render(<App backend={backend} />);
  const view = within(app.container);
  await view.findByText("Systeemstatus");
  navigate(app.container, "Instellingen");
  const company = await view.findByLabelText("Bedrijfsnaam");
  fireEvent.change(company, { target: { value: "Eerste invoer" } });
  fireEvent.click(view.getByRole("button", { name: "Instellingen opslaan" }));
  await waitFor(async () => expect((await backend.getSettings()).company_name).toBe("Eerste invoer"));
  fireEvent.change(company, { target: { value: "Verder getypte invoer" } });
  release();
  await view.findByText(/Opgeslagen/);
  expect((company as HTMLInputElement).value).toBe("Verder getypte invoer");
  fireEvent.click(view.getByRole("button", { name: "Instellingen opslaan" }));
  await waitFor(async () => expect((await backend.getSettings()).company_name).toBe("Verder getypte invoer"));
  expect(view.queryByText(/Instellingen zijn intussen/)).toBeNull();
});
