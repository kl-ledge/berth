import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // Tests read a stylesheet as text (`?inline`) to check what a rule puts where.
  test: { setupFiles: ["./src/testSetup.ts"], css: { include: [/\.css\?inline/] } },
  server: { port: 1420, strictPort: true },
});
