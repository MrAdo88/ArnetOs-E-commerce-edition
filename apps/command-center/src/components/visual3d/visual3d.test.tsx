import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../../App";
import { createMockBackend } from "../../lib/api";
import { resetGpuCapability } from "../../lib/visual3d/capability";

afterEach(() => {
  cleanup();
  resetGpuCapability();
});

describe("Visual Engine 3D in de app (B229)", () => {
  it("het dashboard blijft 2D; 3D alleen in de vergrote weergave, en zonder WebGL2 uitgeschakeld met een eerlijke reden", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const small = screen.getByTestId("neural-web");
    expect(within(small).queryByRole("group", { name: "Weergave van het web" })).toBeNull();
    fireEvent.click(within(small).getByRole("button", { name: /Vergroten/ }));
    const big = await screen.findByTestId("neural-web-big");
    const group = within(big).getByRole("group", { name: "Weergave van het web" });
    expect(within(group).getByRole("button", { name: "2D" }).getAttribute("aria-pressed")).toBe("true");
    const three = within(group).getByRole("button", { name: "3D" }) as HTMLButtonElement;
    // De testomgeving heeft geen WebGL2: 3D kan niet en zegt waarom.
    expect(three.disabled).toBe(true);
    expect(three.title).toMatch(/WebGL2/);
    fireEvent.click(three);
    expect(within(big).queryByTestId("neural-web-3d")).toBeNull();
  });

  it("3D-kwaliteit bij Instellingen wordt bewaard; een onbekende stand wordt geweigerd; de proef kan zonder WebGL2 niet", async () => {
    const backend = createMockBackend();
    expect((await backend.weergaveGet()).visual_kwaliteit).toBe("auto");
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    fireEvent.click(within(document.querySelector(".topbar") as HTMLElement).getByRole("button", { name: "Instellingen" }));
    fireEvent.click(await screen.findByRole("button", { name: /^Algemeen/ }));
    const group = await screen.findByRole("group", { name: "3D-kwaliteit" });
    fireEvent.click(within(group).getByRole("button", { name: "Eco" }));
    await waitFor(async () => expect((await backend.weergaveGet()).visual_kwaliteit).toBe("eco"));
    expect((screen.getByRole("button", { name: "3D testen op deze computer" }) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText(/ondersteunt geen WebGL2/)).toBeTruthy();
    await backend.weergaveSave({ ...(await backend.weergaveGet()), visual_kwaliteit: "max" as never }).then(
      () => {
        throw new Error("onbekende stand bewaard");
      },
      (e) => expect(String(e)).toMatch(/Eco, Balanced of Ultra/),
    );
  });
});
