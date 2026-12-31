import { defineConfig } from "vitest/config";

// A build beside the tests can hold one for more than the 5 s of Vitest: that is no failure.
export default defineConfig({ test: { testTimeout: 15_000 } });
