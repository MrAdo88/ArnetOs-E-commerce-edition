import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
// Lettertypes zitten in de app zelf (werkt zonder internet; B255): Inter voor tekst, JetBrains Mono voor cijfers.
import "@fontsource-variable/inter/index.css";
import "@fontsource-variable/jetbrains-mono/index.css";
import "./styles.css";
import "./studio.css";

// Studio-werkplek (B255) aan; op de Mac ruimte voor de eigen vensterknoppen van macOS.
document.documentElement.dataset.studio = "";
if (/Mac/.test(navigator.platform)) document.documentElement.dataset.os = "mac";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
