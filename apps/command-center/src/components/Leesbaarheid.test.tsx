import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { isAriaQuestionParagraph, isSystemNoteParagraph, RichText } from "./ReportCard";
import { MoreInfo } from "./MoreInfo";
import { createMockBackend } from "../lib/mock";
import { DEFAULT_WEERGAVE } from "../lib/rules";

afterEach(cleanup);

describe("B574 leesbaarheid, chat-kleurrollen en Meer uitleg", () => {
  it("herkent vragen van ARIA en ARNET-systeemnoten los van de hoofdtekst", () => {
    const text = [
      "Je brutomarge is **55%** (€ 55,00 winst per stuk).",
      "",
      "- Verkoopprijs excl. btw: € 100,00",
      "- Inkoopprijs: € 45,00",
      "",
      "Wil je dat ik ook je verzendkosten meeneem?",
      "",
      "Let op: ARNET heeft hiervoor niets verstuurd of betaald; dat gebeurt alleen na jouw goedkeuring.",
    ].join("\n");

    const { container } = render(<RichText text={text} highlightRoles assistantName="ARIA" />);
    const q = container.querySelector(".rt-question");
    expect(q).not.toBeNull();
    expect(q?.textContent).toContain("Vraag van ARIA");
    expect(q?.textContent).toContain("Wil je dat ik ook je verzendkosten meeneem?");

    const note = container.querySelector(".rt-sysnote");
    expect(note).not.toBeNull();
    expect(note?.textContent).toContain("Let op: ARNET heeft hiervoor niets verstuurd");
  });

  it("licht zonder highlightRoles (bijv. rapporten) geen vraagblok uit", () => {
    const { container } = render(<RichText text={"Korte conclusie.\n\nWil je doorgaan?"} />);
    expect(container.querySelector(".rt-question")).toBeNull();
    expect(container.querySelector(".rt-sysnote")).toBeNull();
  });

  it("heeft duidelijke grenzen voor vraag- en systeemnoot-herkenning", () => {
    expect(isAriaQuestionParagraph("Wil je dat ik dit voor je klaarzet?")).toBe(true);
    expect(isAriaQuestionParagraph("Dit is geen vraag.")).toBe(false);
    expect(isAriaQuestionParagraph("Let op: weet je het zeker?")).toBe(false);
    expect(isSystemNoteParagraph("(Nieuwe aanpak geleerd: \"test\".)")).toBe(true);
    expect(isSystemNoteParagraph("Gewoon een gewone zin.")).toBe(false);
  });

  it("toont bij MoreInfo één korte kernzin met uitklapbare uitleg", () => {
    const { container } = render(
      <MoreInfo summary="Korte kernzin.">
        <p>Uitgebreide achtergrondtekst.</p>
      </MoreInfo>,
    );
    expect(screen.getByText("Korte kernzin.")).toBeTruthy();
    expect(screen.getByText("Meer uitleg")).toBeTruthy();
    expect(screen.getByText("Uitgebreide achtergrondtekst.")).toBeTruthy();
    expect(container.querySelector("details")?.open).toBe(false);
  });

  it("bewaart en valideert lettertype, leesruimte en chat-kleuren in weergave", async () => {
    const b = createMockBackend();
    expect(DEFAULT_WEERGAVE.font_family).toBe("inter");
    expect(DEFAULT_WEERGAVE.reading_space).toBe("ruim");
    expect(DEFAULT_WEERGAVE.chat_colors).toBe("neon");

    const cur = await b.weergaveGet();
    const saved = await b.weergaveSave({ ...cur, font_family: "atkinson", reading_space: "normaal", chat_colors: "contrast" });
    expect(saved.font_family).toBe("atkinson");
    expect(saved.reading_space).toBe("normaal");
    expect(saved.chat_colors).toBe("contrast");

    await expect(b.weergaveSave({ ...cur, font_family: "fout" as never })).rejects.toContain("lettertype");
    await expect(b.weergaveSave({ ...cur, reading_space: "fout" as never })).rejects.toContain("leesruimte");
    await expect(b.weergaveSave({ ...cur, chat_colors: "fout" as never })).rejects.toContain("chat-kleuren");
  });
});
