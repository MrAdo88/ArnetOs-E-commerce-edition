import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { onlySourceActions, pageMessage, PAGE_MAX, type AriaResult, type AriaStep } from "../lib/ariaActies";
import { domainOf, isResearch, ResearchCard, SourceSites } from "./ChatResearch";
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

  it("toont live wat ARIA zoekt en daarna de gelezen sites als klikbare chips", () => {
    const { rerender } = render(<ResearchCard steps={[search]} results={[]} running />);
    expect(screen.getByText("Zoeken op internet naar “beste laptop 2026”…")).toBeTruthy();

    const found: AriaResult[] = [
      {
        step: search,
        outcome: "gelukt",
        message: "Gezocht",
        web: { kind: "search", query: "beste laptop 2026", provider: "DuckDuckGo", hits: [{ title: "Tweakers review", url: "https://www.tweakers.net/reviews/1" }] },
      },
    ];
    rerender(<ResearchCard steps={[search]} results={found} />);
    expect(screen.getByText("Gezocht op internet · 1 treffer")).toBeTruthy();
    expect(screen.getByText("tweakers.net")).toBeTruthy();

    rerender(<ResearchCard steps={[read1, read2]} results={[{ step: read1, outcome: "gelukt", message: "Gelezen: Tweakers review (https://www.tweakers.net/reviews/1)\nTekst", web: { kind: "page", url: "https://www.tweakers.net/reviews/1", title: "Tweakers review" } }]} running />);
    expect(screen.getByText("consumentenbond.nl lezen…")).toBeTruthy();

    const pages: AriaResult[] = [
      { step: read1, outcome: "gelukt", message: "Gelezen: Tweakers review (https://www.tweakers.net/reviews/1)\nDe winnaar kost €999.", web: { kind: "page", url: "https://www.tweakers.net/reviews/1", title: "Tweakers review" } },
      { step: read2, outcome: "gelukt", message: "Gelezen: Laptop kopen (https://consumentenbond.nl/laptop)", web: { kind: "page", url: "https://consumentenbond.nl/laptop", title: "Laptop kopen" } },
    ];
    rerender(<ResearchCard steps={[read1, read2]} results={pages} />);
    expect(screen.getByText("2 websites gelezen")).toBeTruthy();
    const chips = screen.getByLabelText("Gelezen websites");
    expect(chips.querySelectorAll("a").length).toBe(2);
    expect(chips.querySelector("a")?.getAttribute("href")).toBe("https://www.tweakers.net/reviews/1");
    expect(screen.queryByText(/De winnaar kost/)).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /Wat ARIA las/ }));
    expect(screen.getByText(/De winnaar kost €999/)).toBeTruthy();
  });

  it("zet internetbronnen onder het antwoord als klikbare sites", () => {
    render(
      <SourceSites
        items={[
          { soort: "internet", label: "Internet (tweakers.net)", detail: "Tweakers review — https://www.tweakers.net/reviews/1" },
          { soort: "administratie", label: "Administratie", detail: "omzet" },
        ]}
      />,
    );
    const link = screen.getByText("tweakers.net").closest("a");
    expect(link?.getAttribute("href")).toBe("https://www.tweakers.net/reviews/1");
    expect(screen.getByText("Tweakers review")).toBeTruthy();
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

describe("B408: opzoeken in één stap op de onderzoekskaart", () => {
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
    expect(screen.getByText("1 website gelezen")).toBeTruthy();
    expect(screen.getByText("“hoogste berg europa”")).toBeTruthy();
    expect(screen.getByText("wikipedia.org", { exact: false })).toBeTruthy();
    expect(screen.queryByText("bergen.nl")).toBeNull();
    fireEvent.click(screen.getByText("Wat ARIA las"));
    expect(screen.getByText(/De Mont Blanc is 4806 m hoog/)).toBeTruthy();
  });

  it("laat opnieuw opzoeken toe in een vervolgstap", () => {
    expect(onlySourceActions("open nu.nl; zoek bronnen op internet over mont blanc")).toBe("zoek bronnen op internet over mont blanc");
  });
});
