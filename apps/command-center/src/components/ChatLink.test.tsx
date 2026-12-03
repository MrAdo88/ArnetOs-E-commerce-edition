import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { backend } from "../lib/api";
import { cleanUrl, linkify } from "./ChatLink";
import { RichText } from "./ReportCard";
import { BrowserDownloads, downloadPercent, formatBytes } from "./BrowserDownloads";
import { createMockBackend } from "../lib/mock";
import type { BrowserDownload } from "../lib/types";

afterEach(cleanup);

describe("Klikbare links in het gesprek", () => {
  it("maakt losse adressen klikbaar zonder de punt aan het eind", () => {
    render(<p>{linkify("De pagina is: https://visualstudio.microsoft.com/visual-cpp-build-tools/.")}</p>);
    const a = screen.getByRole("link");
    expect(a.getAttribute("href")).toBe("https://visualstudio.microsoft.com/visual-cpp-build-tools/");
    expect(a.textContent).toBe("https://visualstudio.microsoft.com/visual-cpp-build-tools/");
  });

  it("ondersteunt markdown-links en www-adressen", () => {
    render(<p>{linkify("Zie [de downloadpagina](https://aka.ms/vs/17/release/vs_BuildTools.exe) of www.microsoft.com")}</p>);
    const links = screen.getAllByRole("link");
    expect(links[0].textContent).toBe("de downloadpagina");
    expect(links[0].getAttribute("href")).toBe("https://aka.ms/vs/17/release/vs_BuildTools.exe");
    expect(links[1].getAttribute("href")).toBe("https://www.microsoft.com");
  });

  it("houdt haakjes in een adres, maar niet een afsluitend haakje van de zin", () => {
    expect(cleanUrl("https://nl.wikipedia.org/wiki/Rust_(programmeertaal)").url).toBe("https://nl.wikipedia.org/wiki/Rust_(programmeertaal)");
    expect(cleanUrl("https://example.com/a),").url).toBe("https://example.com/a");
  });

  it("links in ARIA-antwoorden (ook in opsommingen en vet) openen in de ARNET Browser", () => {
    const open = vi.spyOn(backend, "browserOpen");
    render(<RichText text={"* Download via **https://aka.ms/vs/17/release/vs_BuildTools.exe**\n* Klaar"} />);
    fireEvent.click(screen.getByRole("link"));
    expect(open).toHaveBeenCalledWith("https://aka.ms/vs/17/release/vs_BuildTools.exe", false, "standaard");
    open.mockRestore();
  });

  it("laat code-opmaak met rust", () => {
    render(<RichText text={"Gebruik `https://example.com` letterlijk"} />);
    expect(screen.queryByRole("link")).toBeNull();
  });
});

describe("Downloads in Activiteit", () => {
  const base: BrowserDownload = { id: 1, url: "https://aka.ms/x", name: "vs_BuildTools.exe", path: "C:\\x", received: 0, total: 0, state: "bezig", started_at: "" };

  it("rekent voortgang en grootte goed uit", () => {
    expect(downloadPercent({ ...base, received: 2_000_000, total: 4_000_000 })).toBe(50);
    expect(downloadPercent(base)).toBeNull();
    expect(downloadPercent({ ...base, state: "klaar" })).toBe(100);
    expect(formatBytes(4_404_019)).toBe("4,2 MB");
  });

  it("toont niets zonder downloads en een voortgangsbalk tijdens een download", async () => {
    const empty = createMockBackend();
    const { container, unmount } = render(<BrowserDownloads backend={empty} />);
    await new Promise((r) => setTimeout(r, 20));
    expect(container.textContent).toBe("");
    unmount();

    const b = { ...createMockBackend(), browserDownloads: async () => [{ ...base, received: 1_048_576, total: 4_194_304 }] };
    render(<BrowserDownloads backend={b} />);
    const bar = await screen.findByRole("progressbar", { name: "Voortgang vs_BuildTools.exe" });
    expect(bar.getAttribute("aria-valuenow")).toBe("25");
    expect(screen.getByText(/25% · 1 MB van 4 MB/)).toBeTruthy();
  });

  it("klare download: openen-knop roept de app aan", async () => {
    const openFn = vi.fn(async () => undefined);
    const b = { ...createMockBackend(), browserDownloads: async () => [{ ...base, state: "klaar" as const, received: 10, total: 10 }], browserDownloadOpen: openFn };
    render(<BrowserDownloads backend={b} />);
    fireEvent.click(await screen.findByRole("button", { name: "Open vs_BuildTools.exe" }));
    expect(openFn).toHaveBeenCalledWith(1, false);
  });
});
