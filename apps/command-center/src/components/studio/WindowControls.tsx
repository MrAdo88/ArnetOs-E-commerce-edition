// Eigen vensterknoppen (B255): het venster heeft geen standaard titelbalk meer (Windows en Linux).
// Op de Mac houdt het venster de eigen knoppen van macOS (links); daar tekenen we niets.
// Buiten de desktop-app (browser, tests) staan deze knoppen er niet.
import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useState } from "react";

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const isMac = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

export function WindowControls() {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    if (!inTauri || isMac) return;
    let stop: (() => void) | undefined;
    void import("@tauri-apps/api/window").then(async ({ getCurrentWindow }) => {
      const w = getCurrentWindow();
      setMaximized(await w.isMaximized());
      stop = await w.onResized(async () => setMaximized(await w.isMaximized()));
    });
    return () => stop?.();
  }, []);
  if (!inTauri || isMac) return null;
  const act = (what: "minimize" | "toggleMaximize" | "close") =>
    void import("@tauri-apps/api/window").then(({ getCurrentWindow }) => getCurrentWindow()[what]());
  return (
    <div className="win-ctrls">
      <button type="button" className="win-btn" onClick={() => act("minimize")} aria-label="Minimaliseren" title="Minimaliseren">
        <Minus size={15} strokeWidth={1.5} aria-hidden />
      </button>
      <button type="button" className="win-btn" onClick={() => act("toggleMaximize")} aria-label={maximized ? "Verkleinen" : "Maximaliseren"} title={maximized ? "Verkleinen" : "Maximaliseren"}>
        {maximized ? <Copy size={13} strokeWidth={1.5} aria-hidden /> : <Square size={13} strokeWidth={1.5} aria-hidden />}
      </button>
      <button type="button" className="win-btn close" onClick={() => act("close")} aria-label="Sluiten" title="Sluiten">
        <X size={15} strokeWidth={1.5} aria-hidden />
      </button>
    </div>
  );
}
