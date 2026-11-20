import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { DownloadProgressLine } from "./VoiceDownloadBar";

afterEach(cleanup);

describe("laadbalk spraakdownloads (B223)", () => {
  it("toont echt percentage en megabytes", () => {
    render(<DownloadProgressLine items={[{ file: "ggml-large-v3-turbo-q5_0.bin", done: 273_000_000, total: 547_000_000 }]} />);
    expect(screen.getByText("273 MB van 547 MB (49%)")).toBeTruthy();
    expect(screen.getByRole("progressbar").getAttribute("value")).toBe("49");
  });
  it("zonder meting geen verzonnen getal", () => {
    render(<DownloadProgressLine items={[]} />);
    expect(screen.getByText("Downloaden starten…")).toBeTruthy();
    expect(screen.queryByText(/%/)).toBeNull();
  });
});
