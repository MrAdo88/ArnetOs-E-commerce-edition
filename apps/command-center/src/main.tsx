import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
// Lettertypes zitten in de app zelf (werkt zonder internet; B256/B574): Inter, Atkinson Hyperlegible, Lexend, Plus Jakarta Sans en JetBrains Mono.
import "@fontsource-variable/inter/index.css";
import "@fontsource/atkinson-hyperlegible/400.css";
import "@fontsource/atkinson-hyperlegible/700.css";
import "@fontsource-variable/lexend/index.css";
import "@fontsource-variable/plus-jakarta-sans/index.css";
import "@fontsource-variable/jetbrains-mono/index.css";
import "./styles.css";
import "./studio.css";

// Studio-werkplek (B256) aan; op de Mac ruimte voor de eigen vensterknoppen van macOS.
document.documentElement.dataset.studio = "";
if (/Mac/.test(navigator.platform)) document.documentElement.dataset.os = "mac";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
