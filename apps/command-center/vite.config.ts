import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import { fileURLToPath } from "node:url";

// Tauri verwacht een vaste poort tijdens ontwikkelen.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // De repo-map mag gelezen worden: de demo-backend leest dezelfde databestanden als de kern
  // (crates/arnet-core/data) en de pakketlijsten van de ISO's (softwareregister, B160).
  server: { port: 1420, strictPort: true, fs: { allow: [fileURLToPath(new URL("../..", import.meta.url))] } },
  build: { target: "es2022" },
  test: {
    environment: "jsdom",
  },
});
