import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { onlySourceActions, pageMessage, PAGE_MAX, type AriaResult, type AriaStep } from "../lib/ariaActies";
import { domainOf, isResearch, ResearchCard } from "./ChatResearch";
import { backend } from "../lib/api";
import { TurnActivity } from "./TurnActivity";

afterEach(() => cleanup());

const search: AriaStep = { type: "webSearch", query: "beste laptop 2026" } as AriaStep;
const read1: AriaStep = { type: "readUrl", url: "https://www.tweakers.net/reviews/1" } as AriaStep;
const read2: AriaStep = { type: "readUrl", url: "https://consumentenbond.nl/laptop" } as AriaStep;

describe("B407: ARIA doet onderzoek op internet en laat zien welke sites ze las", () => {
  it("geeft ARIA de hoofdtekst, omschrijving en tabellen van een pagina met een vaste kopregel voor de bronnen", () => {
    const msg = pageMessage(
      {
        url: "https://a.nl/x",
        final_url: "https://a.nl/x",
        redirected_elsewhere: false,
        login_required: false,
        title: "Laptop   test",
        headings: ["Test"],
        text: "kort",
        description: "De beste laptops getest.",
        content: `# Test\n${"woord ".repeat(1000)}`,
        tables: [[["Model", "Prijs"], ["A", "€999"]]],
        warnings: [],
        note: "",
      },
      "https://a.nl/x",
    );
    const lines = msg.split("\n");
    expect(lines[0]).toBe("Gelezen: Laptop test (https://a.nl/x)");
    expect(lines[1]).toBe("Omschrijving: De beste laptops getest.");
    expect(msg).toContain("# Test");
    expect(msg).toContain("| Model | Prijs |\n| --- | --- |\n| A | €999 |");
    expect(msg.length).toBeLessThan(PAGE_MAX + 400);
  });

  it("laat zoeken op internet toe in een automatische vervolgstap", () => {
    expect(onlySourceActions("open nu.nl; zoek op internet naar beste laptop")).toBe("zoek op internet naar beste laptop");
    expect(isResearch([search, read1])).toBe(true);
    expect(isResearch([search, { type: "weather", place: "Utrecht" } as unknown as AriaStep])).toBe(false);
    expect(domainOf("https://www.tweakers.net/reviews/1?x=1")).toBe("tweakers.net");
  });

  it("toont het onderzoek live als kleine werkstappen met het logo van elke site, daarna ingeklapt tot één regel", async () => {
    const icon = vi.spyOn(backend, "ariaFavicon").mockImplementation(async (host) => (host === "tweakers.net" ? "data:image/png;base64,iVBORw0KGgo=" : null));
    const { rerender, container } = render(<ResearchCard steps={[search, read1, read2]} results={[]} running />);
    expect(screen.getByText("Zoeken op internet naar “beste laptop 2026”…")).toBeTruthy();

    const found: AriaResult = {
      step: search,
      outcome: "gelukt",
      message: "Gezocht",
      web: { kind: "search", query: "beste laptop 2026", provider: "DuckDuckGo", hits: [{ title: "Tweakers review", url: "https://www.tweakers.net/reviews/1" }] },
    };
    rerender(<ResearchCard steps={[search, read1, read2]} results={[found]} running />);
    expect(screen.getByText("Gezocht op internet: “beste laptop 2026”")).toBeTruthy();
    expect(screen.getByText("tweakers.net lezen…")).toBeTruthy();
    // Het logo komt via ARNET (data-adres); zonder logo de eerste letter.
    await waitFor(() => expect(container.querySelector("img.site-icon")?.getAttribute("src")).toMatch(/^data:image\/png/));

    const page1: AriaResult = { step: read1, outcome: "gelukt", message: "Gelezen: Tweakers review (https://www.tweakers.net/reviews/1)\nDe winnaar kost €999.", web: { kind: "page", url: "https://www.tweakers.net/reviews/1", title: "Tweakers review" } };
    rerender(<ResearchCard steps={[search, read1, read2]} results={[found, page1]} running />);
    expect(screen.getByText("consumentenbond.nl lezen…")).toBeTruthy();
    expect(screen.getByText("tweakers.net").closest("a")?.getAttribute("href")).toBe("https://www.tweakers.net/reviews/1");
    await waitFor(() => expect(container.querySelector(".site-icon.letter")?.textContent).toBe("C"));

    const page2: AriaResult = { step: read2, outcome: "gelukt", message: "Gelezen: Laptop kopen (https://consumentenbond.nl/laptop)", web: { kind: "page", url: "https://consumentenbond.nl/laptop", title: "Laptop kopen" } };
    rerender(<ResearchCard steps={[search, read1, read2]} results={[found, page1, page2]} />);
    // Klaar: geen lijst achteraf, maar één regel (uitklapbaar) zoals "Nagedacht".
    const summary = screen.getByRole("button", { name: /2 websites onderzocht/ });
    expect(screen.queryByText("tweakers.net")).toBeNull();
    expect(summary.querySelectorAll(".site-icon").length).toBe(2);
    fireEvent.click(summary);
    expect(screen.getByText("tweakers.net")).toBeTruthy();
    expect(screen.getByText("Laptop kopen")).toBeTruthy();
    expect(screen.queryByText(/De winnaar kost/)).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /Wat ARIA las/ }));
    expect(screen.getByText(/De winnaar kost €999/)).toBeTruthy();
    expect(icon).toHaveBeenCalledWith("tweakers.net");
    icon.mockRestore();
  });

  it("toont bij het nadenken welke webpagina's ARIA las", () => {
    render(
      <TurnActivity
        live
        startedAt={Date.now()}
        record={{
          stages: [
            { kind: "onderzoek", detail: "2 webpagina('s) gelezen:\nTweakers (https://www.tweakers.net/r)\nhttps://consumentenbond.nl/l", at: 10 },
            { kind: "schrijven", detail: "", at: 20 },
          ],
          thinking: "",
          ms: 0,
        }}
      />,
    );
    expect(screen.getByText("2 webpagina('s) gelezen:")).toBeTruthy();
    expect(screen.getByText("tweakers.net")).toBeTruthy();
    expect(screen.getByText("consumentenbond.nl")).toBeTruthy();
  });
});

describe("B410: opzoeken in één stap", () => {
  it("toont de zoekopdracht en alleen de echt gelezen sites; de volledige tekst staat ingeklapt", () => {
    const step = { type: "webResearch", query: "hoogste berg europa" } as AriaStep;
    expect(isResearch([step])).toBe(true);
    const result: AriaResult = {
      step,
      outcome: "gelukt",
      message: "Opgezocht op internet",
      record: "Gelezen: Mont Blanc (https://nl.wikipedia.org/wiki/Mont_Blanc)\nDe Mont Blanc is 4806 m hoog.",
      web: {
        kind: "research",
        query: "hoogste berg europa",
        provider: "DuckDuckGo",
        pages: [
          { url: "https://nl.wikipedia.org/wiki/Mont_Blanc", title: "Mont Blanc", ok: true },
          { url: "https://bergen.nl/x", title: "Niet gelezen", ok: false },
        ],
      },
    };
    render(<ResearchCard steps={[step]} results={[result]} />);
    fireEvent.click(screen.getByRole("button", { name: /1 website onderzocht/ }));
    expect(screen.getByText("Opgezocht: “hoogste berg europa”")).toBeTruthy();
    expect(screen.getByText("nl.wikipedia.org")).toBeTruthy();
    expect(screen.getByText("bergen.nl niet te lezen")).toBeTruthy();
    fireEvent.click(screen.getByText("Wat ARIA las"));
    expect(screen.getByText(/De Mont Blanc is 4806 m hoog/)).toBeTruthy();
  });

  it("laat opnieuw opzoeken toe in een vervolgstap", () => {
    expect(onlySourceActions("open nu.nl; zoek bronnen op internet over mont blanc")).toBe("zoek bronnen op internet over mont blanc");
  });
});
