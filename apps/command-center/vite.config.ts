import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

// Tauri verwacht een vaste poort tijdens ontwikkelen.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // De repo-map mag gelezen worden: de demo-backend leest dezelfde databestanden als de kern
  // (crates/arnet-core/data) en de pakketlijsten van de ISO's (softwareregister, B161).
  server: { port: 1420, strictPort: true, fs: { allow: ["../.."] } },
  build: { target: "es2022" },
  test: {
    environment: "jsdom",
    // Wachttijd van findBy*/waitFor: 5 s i.p.v. 1 s, zodat trage pc's geen valse fouten geven.
    setupFiles: ["./src/testSetup.ts"],
  },
});
