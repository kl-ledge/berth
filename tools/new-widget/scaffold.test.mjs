import assert from "node:assert/strict";
import test from "node:test";
import { scaffold } from "./scaffold.mjs";

const REGISTRY = `import { clockManifest } from "./clock/manifest";
import type { WidgetKind } from "./snapshot";
import type { WidgetManifest } from "./types";

/** Every widget Berth can place, one line per widget. */
export const registry: readonly WidgetManifest[] = [
  entry(clockManifest),
];
`;
const MOD = `// new-widget: modules
mod network;

pub fn all() -> Vec<Arc<dyn Source>> {
    vec![
        Arc::new(network::NetworkSource),
        // new-widget: sources
    ]
}
`;
const REGISTRY_PATH = "packages/widgets/src/registry.ts";
const MOD_PATH = "apps/berth/src-tauri/src/sources/mod.rs";
const FILES = { [REGISTRY_PATH]: REGISTRY, [MOD_PATH]: MOD };

test("scaffold adds the folder and one registry line", () => {
  const out = scaffold("world-clock", { source: false }, { [REGISTRY_PATH]: REGISTRY });
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes('kind: "world-clock"'));
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes('glyph: "'));
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes('source: () => "'));
  assert.ok(out["packages/widgets/src/world-clock/WorldClock.tsx"]);
  assert.ok(out["packages/widgets/src/world-clock/WorldClock.test.tsx"]);
  const registry = out[REGISTRY_PATH];
  assert.ok(registry.includes("entry(worldClockManifest),"));
  assert.ok(registry.includes('import { worldClockManifest } from "./world-clock/manifest";'));
  assert.equal(
    Object.keys(out).some((p) => p.includes("src-tauri")),
    false,
  );
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes("select: () => null,"));
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes("sample: () => null,"));
  assert.equal(out["packages/widgets/src/world-clock/sample.ts"], undefined);
});

test("--source also adds the Rust source and its registration", () => {
  const out = scaffold("world-clock", { source: true }, FILES);
  const rust = out["apps/berth/src-tauri/src/sources/world_clock.rs"];
  assert.ok(rust.includes('"world-clock"'));
  assert.ok(rust.includes("pub struct WorldClockSource;"));
  assert.ok(rust.includes("loop {\n            publisher.wait_wanted();\n            while publisher.wanted() {"));
  assert.ok(rust.includes("std::thread::sleep(STEP);"));
  const manifest = out["packages/widgets/src/world-clock/manifest.ts"];
  assert.ok(manifest.includes('select: (s) => s.widgets["world-clock"] ?? null,'));
  assert.ok(manifest.includes("WidgetManifest<unknown>"));
  assert.ok(manifest.includes('import { worldClockSample } from "./sample";'));
  assert.ok(manifest.includes("sample: worldClockSample,"));
  assert.ok(out["packages/widgets/src/world-clock/sample.ts"].includes("export function worldClockSample(): unknown {"));
  assert.ok(out["packages/widgets/src/world-clock/WorldClock.tsx"].includes("WidgetProps<unknown>"));
  const lines = out[MOD_PATH].split("\n");
  const modules = lines.indexOf("// new-widget: modules");
  assert.deepEqual(lines.slice(modules + 1, modules + 3), ["mod network;", "mod world_clock;"]);
  const sources = lines.findIndex((l) => l.includes("// new-widget: sources"));
  assert.equal(lines[sources - 1].trim(), "Arc::new(world_clock::WorldClockSource),");
});

test("--source keeps the mod block sorted, at the end and in the middle", () => {
  const withMods = { ...FILES, [MOD_PATH]: MOD.replace("mod network;", "mod network;\nmod publisher;\nmod system;") };
  const block = (id) => {
    const lines = scaffold(id, { source: true }, withMods)[MOD_PATH].split("\n");
    const start = lines.indexOf("// new-widget: modules") + 1;
    return lines.slice(start, start + 4);
  };
  assert.deepEqual(block("world-clock"), ["mod network;", "mod publisher;", "mod system;", "mod world_clock;"]);
  assert.deepEqual(block("pomodoro"), ["mod network;", "mod pomodoro;", "mod publisher;", "mod system;"]);
});

test("refuses a bad or taken id", () => {
  assert.throws(() => scaffold("Bad", { source: false }, FILES), /invalid/);
  assert.throws(() => scaffold("a", { source: false }, FILES), /invalid/);
  assert.throws(() => scaffold("clock", { source: false }, FILES), /already/);
  assert.throws(() => scaffold("network", { source: true }, FILES), /already/);
});
