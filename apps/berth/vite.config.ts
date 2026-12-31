import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // Tests read a stylesheet as text (`?inline`) to check what a rule puts where.
  test: {
    setupFiles: ["./src/testSetup.ts"],
    css: { include: [/\.css\?inline/] },
    // A build beside the tests can hold one for more than the 5 s of Vitest: that is no failure.
    testTimeout: 15_000,
  },
  server: { port: 1420, strictPort: true },
});
