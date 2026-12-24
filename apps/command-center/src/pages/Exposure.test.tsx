import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/mock";
import { GROUPS, PAGES } from "../lib/navigatie";

afterEach(cleanup);

describe("Exposure menu-optie en scherm (Fase 2)", () => {
  it("staat direct als hoofdmenu-optie Exposure in navigatie en opent het scherm", async () => {
    expect(PAGES.exposure.label).toBe("Exposure");
    expect(GROUPS.some((g) => g.id === "exposure" && g.pages.includes("exposure"))).toBe(true);

    render(<App backend={createMockBackend()} />);

    const navBtn = await screen.findByRole("button", { name: /^Exposure$/i });
    fireEvent.click(navBtn);

    expect(await screen.findByRole("heading", { level: 1, name: "Exposure" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: /Overzicht & Campagnes/i })).toBeTruthy();
    expect(screen.getByRole("tab", { name: /Software & Tools/i })).toBeTruthy();
  });

  it("maakt een campagne aan met automatische UTM-link, voegt promo-video toe en toont Media-Kit", async () => {
    render(<App backend={createMockBackend()} />);

    fireEvent.click(await screen.findByRole("button", { name: /^Exposure$/i }));
    fireEvent.click(await screen.findByRole("button", { name: /Nieuwe Exposure-campagne/i }));

    fireEvent.change(screen.getByPlaceholderText(/Zomer Lancering 2026/i), { target: { value: "Sneaker Drop" } });
    fireEvent.change(screen.getByPlaceholderText(/Arnet Sneaker/i), { target: { value: "Arnet Runner" } });
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/jouwwebsite\.nl/i), { target: { value: "https://arnet.nl/runner" } });
    fireEvent.click(screen.getByRole("button", { name: /Campagne aanmaken/i }));

    await waitFor(() => {
      expect(screen.getAllByText(/utm_source=arnet-exposure/i).length).toBeGreaterThanOrEqual(2);
    });
    expect(screen.getByText(/Clipper & Creator Briefing — Arnet Runner/i)).toBeTruthy();

    fireEvent.change(screen.getByPlaceholderText(/Bestandspad of https:\/\/-link/i), { target: { value: "C:/Videos/runner.mp4" } });
    fireEvent.change(screen.getByPlaceholderText(/Hook 1/i), { target: { value: "Hoofd Promo 15s" } });
    fireEvent.click(screen.getByRole("button", { name: /Materiaal toevoegen/i }));

    await waitFor(() => {
      expect(screen.getAllByText(/Hoofd Promo 15s/).length).toBeGreaterThanOrEqual(1);
    });
  });

  it("rekent CPM-deals met cap uit en toont alle 8 open-source tools onder Software & Tools", async () => {
    render(<App backend={createMockBackend()} />);

    fireEvent.click(await screen.findByRole("button", { name: /^Exposure$/i }));
    fireEvent.click(screen.getByRole("tab", { name: /Outreach & Deals/i }));
    fireEvent.click(screen.getByRole("button", { name: /Uitbetaling berekenen/i }));

    await waitFor(() => {
      expect(screen.getAllByText(/Uitbetaling:\s*€\s*125,00/i).length).toBeGreaterThanOrEqual(1);
    });

    fireEvent.click(screen.getByRole("tab", { name: /Software & Tools/i }));
    await waitFor(() => {
      expect(screen.getByText(/4 van 8 tools gereed/i)).toBeTruthy();
    });
    expect(screen.getByLabelText("yt-dlp")).toBeTruthy();
    expect(screen.getByLabelText("Auto-Editor")).toBeTruthy();
    expect(screen.getByLabelText("faster-whisper")).toBeTruthy();
    expect(screen.getByLabelText("SearXNG")).toBeTruthy();
    expect(screen.getByLabelText("Postiz")).toBeTruthy();
  });

  it("Fase 3: zoekt clippers over 6 platforms, maakt tariefaanvragen, vraagt goedkeuring, sluit deal en verifieert clip", async () => {
    render(<App backend={createMockBackend()} />);

    fireEvent.click(await screen.findByRole("button", { name: /^Exposure$/i }));
    fireEvent.click(await screen.findByRole("button", { name: /Nieuwe Exposure-campagne/i }));
    fireEvent.change(screen.getByPlaceholderText(/Zomer Lancering 2026/i), { target: { value: "Viral Watch" } });
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/jouwwebsite\.nl/i), { target: { value: "https://arnet.nl/watch" } });
    fireEvent.click(screen.getByRole("button", { name: /Campagne aanmaken/i }));
    await waitFor(() => expect(screen.getAllByText(/utm_source=arnet-exposure/i).length).toBeGreaterThanOrEqual(2));

    // Discovery tab -> zoeken op alle 6 platforms
    fireEvent.click(screen.getByRole("tab", { name: /Clippers & Accounts/i }));
    fireEvent.click(screen.getByRole("button", { name: /Zoek clippers & accounts/i }));
    await waitFor(() => expect(screen.getByText(/@clipzone_nl/)).toBeTruthy());
    expect(screen.getAllByText(/r\/TechFindsNL/).length).toBeGreaterThanOrEqual(1);

    // Batch tariefaanvragen opstellen -> springt naar Outreach & Deals
    fireEvent.click(screen.getByRole("button", { name: /Maak tariefaanvragen/i }));
    await waitFor(() => expect(screen.getAllByRole("button", { name: /Aanbieden ter goedkeuring/i }).length).toBeGreaterThanOrEqual(1));

    // Eerste bericht ter goedkeuring aanbieden
    fireEvent.click(screen.getAllByRole("button", { name: /Aanbieden ter goedkeuring/i })[0]);
    await waitFor(() => expect(screen.getByText(/aangeboden bij Goedkeuringen/i)).toBeTruthy());

    // Deal aanmaken en clip verifiëren
    fireEvent.click(screen.getByRole("button", { name: /Deal aanmaken/i }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Clip verifiëren/i })).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: /Clip verifiëren/i }));
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/www\.tiktok\.com\/@clipper/i), {
      target: { value: "https://www.tiktok.com/@clipzone_nl/video/12345" },
    });
    fireEvent.click(screen.getByRole("button", { name: /Controleer & bereken/i }));
    await waitFor(() => expect(screen.getAllByText(/€\s*125,00/i).length).toBeGreaterThanOrEqual(1));
  }, 15_000);

  it("Fase 4 & 5: maakt 7-platform contentpakket, 9:16 clip, en genereert + activeert + voert Groot Exposure-Plan uit", async () => {
    render(<App backend={createMockBackend()} />);

    fireEvent.click(await screen.findByRole("button", { name: /^Exposure$/i }));
    fireEvent.click(await screen.findByRole("button", { name: /Nieuwe Exposure-campagne/i }));
    fireEvent.change(screen.getByPlaceholderText(/Zomer Lancering 2026/i), { target: { value: "Mega Brand" } });
    fireEvent.change(screen.getByPlaceholderText(/Arnet Sneaker/i), { target: { value: "Arnet Audio" } });
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/jouwwebsite\.nl/i), { target: { value: "https://arnet.nl/audio" } });
    fireEvent.click(screen.getByRole("button", { name: /Campagne aanmaken/i }));
    await waitFor(() => expect(screen.getAllByText(/utm_source=arnet-exposure/i).length).toBeGreaterThanOrEqual(2));

    // Fase 4: Eigen Accounts & Content -> 7-platform contentpakket genereren
    fireEvent.click(screen.getByRole("tab", { name: /Eigen Accounts & Content/i }));
    fireEvent.click(await screen.findByRole("button", { name: /Maak 7-platform contentpakket/i }));
    await waitFor(() => expect(screen.getByText(/Eigen posts inplannen & publiceren \(7\)/i)).toBeTruthy());

    // Eerste niet-Snapchat post aanbieden ter goedkeuring
    fireEvent.click(screen.getAllByRole("button", { name: /Aanbieden ter goedkeuring/i })[0]);
    await waitFor(() => expect(screen.getByText(/aangeboden bij Goedkeuringen/i)).toBeTruthy());

    // Fase 5: Groot Exposure-Plan -> 30-dagen plan maken, goedkeuren & eerste autonome stap draaien
    fireEvent.click(screen.getByRole("tab", { name: /Groot Exposure-Plan/i }));
    fireEvent.click(screen.getByRole("button", { name: /30-dagen Groot Plan maken/i }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Plan goedkeuren & uitvoeren/i })).toBeTruthy());

    fireEvent.click(screen.getByRole("button", { name: /Plan goedkeuren & uitvoeren/i }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Volgende stap nu uitvoeren/i })).toBeTruthy());

    fireEvent.click(screen.getByRole("button", { name: /Volgende stap nu uitvoeren/i }));
    await waitFor(() => expect(screen.getAllByText(/7 conceptposts aangemaakt/i).length).toBeGreaterThanOrEqual(1));
  }, 15_000);

  it("Exposure 2.0: 1-Klik Launchpad, 5-stappen Roadmap, Snelgids, 3-Hook Generator en Virale Hooks werken end-to-end", async () => {
    render(<App backend={createMockBackend()} />);

    fireEvent.click(await screen.findByRole("button", { name: /^Exposure$/i }));
    // Snelgids openen
    fireEvent.click(await screen.findByRole("button", { name: /Hoe werkt Exposure\?/i }));
    expect(screen.getByText(/1\. Wat is een clipper of theme page\?/i)).toBeTruthy();

    // 1-Klik Launchpad invullen en starten
    fireEvent.change(screen.getByPlaceholderText(/Bijv\. Mijn Product of Merk/i), { target: { value: "ARNET Hoodie" } });
    fireEvent.change(screen.getByPlaceholderText(/https:\/\/mijnmerk\.nl\/product/i), { target: { value: "https://arnet.nl/hoodie" } });
    fireEvent.click(screen.getByRole("button", { name: /Start volledige Exposure-opzet/i }));
    await waitFor(() => expect(screen.getByText(/Exposure-machine gestart voor/i)).toBeTruthy());

    // Live Exposure-Funnel zichtbaar
    expect(screen.getByText(/Live Exposure-Funnel & Budgetbewaking/i)).toBeTruthy();

    // Tab 4: 3-Hook Generator + Inline Bewerken
    fireEvent.click(screen.getByRole("tab", { name: /Eigen Accounts & Content/i }));
    fireEvent.click(await screen.findByRole("button", { name: /Genereer 3 virale varianten/i }));
    await waitFor(() => expect(screen.getByText(/Eigen posts inplannen & publiceren \(10\)/i)).toBeTruthy());

    // Tab 5: Virale Video-Hooks en budgetverdeling zichtbaar
    fireEvent.click(screen.getByRole("tab", { name: /Groot Exposure-Plan/i }));
    await waitFor(() => expect(screen.getByText(/Virale Video-Hooks & Openingszinnen/i)).toBeTruthy());
    expect(screen.getByText(/Voorgestelde budgetverdeling/i)).toBeTruthy();
  }, 15_000);
});
