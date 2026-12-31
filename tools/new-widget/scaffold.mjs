// Pure core of `pnpm new-widget`: turns the current registry and source list into the files to write.

const REGISTRY = "packages/widgets/src/registry.ts";
const SOURCES_MOD = "apps/berth/src-tauri/src/sources/mod.rs";
const ID = /^[a-z][a-z0-9-]{1,31}$/;

const camel = (id) => id.replace(/-([a-z0-9])/g, (_, c) => c.toUpperCase());
const pascal = (id) => camel(id).replace(/^./, (c) => c.toUpperCase());
const title = (id) => id.replace(/-/g, " ").replace(/^./, (c) => c.toUpperCase());

function need(files, path) {
  if (typeof files[path] !== "string") throw new Error(`missing file content: ${path}`);
  return files[path];
}

/** Inserts `line` right after the first line containing `marker` (or before it, if `before`). */
function atMarker(text, marker, line, before, path) {
  const lines = text.split("\n");
  const at = lines.findIndex((l) => l.includes(marker));
  if (at < 0) throw new Error(`marker "${marker}" not found in ${path}`);
  lines.splice(before ? at : at + 1, 0, line);
  return lines.join("\n");
}

/** Inserts `mod <name>;` in alphabetical order inside the block of `mod` lines that follows the modules marker (rustfmt keeps that order). */
function insertMod(text, name) {
  const lines = text.split("\n");
  const marker = lines.findIndex((l) => l.includes("// new-widget: modules"));
  if (marker < 0) throw new Error(`marker "// new-widget: modules" not found in ${SOURCES_MOD}`);
  let at = marker + 1;
  while (at < lines.length) {
    const m = /^(?:pub )?mod (\w+);$/.exec(lines[at]);
    if (!m || m[1] > name) break;
    at += 1;
  }
  lines.splice(at, 0, `mod ${name};`);
  return lines.join("\n");
}

function manifestTs(id, Name, withSource) {
  return `import type { WidgetManifest } from "../types";
import { ${Name} } from "./${Name}";
${withSource ? `import { ${camel(id)}Sample } from "./sample";\n` : ""}
/** The ${id} widget. */
export const ${camel(id)}Manifest: WidgetManifest<${withSource ? "unknown" : "null"}> = {
  kind: "${id}",
  name: "${title(id)}", // TODO: French name shown in the gallery
  description: "À compléter.", // TODO: one French line shown in the gallery
  glyph: "M4 4h16v16H4z", // TODO: the widget's icon, one SVG path in a 24 × 24 box
  source: () => "À compléter.", // TODO: where the data comes from, shown under the name in the tile menu
  sizes: ["small", "wide", "large"],
  select: ${withSource ? `(s) => s.widgets["${id}"] ?? null` : "() => null"},
  sample: ${withSource ? `${camel(id)}Sample` : "() => null"},
  Component: ${Name},
};
`;
}

function sampleTs(id) {
  return `/**
 * Made-up data for the gallery's preview, in the shape the source publishes.
 * @returns The data, the same at each call.
 */
export function ${camel(id)}Sample(): unknown {
  return {}; // TODO: values that fill every size, without a real person's name or an address
}
`;
}

function componentTsx(Name, withSource) {
  return `import { Tile } from "../Tile";
import type { WidgetProps } from "../types";

/**
 * The ${Name} widget: draws its card in the size the tile has.
 * @param props - Size, data and the current time.
 */
export function ${Name}({ size }: WidgetProps<${withSource ? "unknown" : "null"}>) {
  return (
    <Tile size={size}>
      <span style={{ color: "var(--at-ink)" }}>${Name}</span>
    </Tile>
  );
}
`;
}

function testTsx(id, Name) {
  return `// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { ${camel(id)}Manifest } from "./manifest";
import { ${Name} } from "./${Name}";

afterEach(cleanup);

test.each(${camel(id)}Manifest.sizes)("renders in the %s size", (size) => {
  const view = render(<${Name} size={size} data={null} now={new Date(2026, 11, 7, 10, 0)} />);
  expect(view.container.firstChild).not.toBeNull();
});
`;
}

function rustSource(id, Name) {
  return `//! The ${id} widget's source.

use std::sync::Arc;
use std::time::Duration;

use super::{Publisher, Source};

/// Pause between two measures.
const STEP: Duration = Duration::from_secs(2);

/// Feeds the \`${id}\` widget; replace the body of the inner loop with the real measure.
pub struct ${Name}Source;

impl Source for ${Name}Source {
    fn kind(&self) -> &'static str {
        "${id}"
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        loop {
            publisher.wait_wanted();
            while publisher.wanted() {
                publisher.publish(serde_json::json!({}));
                std::thread::sleep(STEP);
            }
        }
    }
}
`;
}

/**
 * Computes the files a new widget needs.
 * @param {string} id - The widget kind, lowercase with hyphens (2 to 32 characters).
 * @param {{ source: boolean }} opts - `source` also creates the Rust source and registers it.
 * @param {Record<string, string>} files - Current content of `registry.ts` and, with `source`, of `sources/mod.rs`, by repo-relative path.
 * @returns {Record<string, string>} Content to write, by repo-relative path.
 * @throws {Error} For an invalid or already used identifier.
 */
export function scaffold(id, opts, files) {
  if (!ID.test(id)) throw new Error(`invalid id "${id}": use ${ID} (lowercase letters, digits, hyphens)`);
  const registry = need(files, REGISTRY);
  const rustName = id.replace(/-/g, "_");
  const mod = opts.source ? need(files, SOURCES_MOD) : "";
  const taken =
    registry.includes(`"./${id}/manifest"`) ||
    registry.includes(`kind: "${id}"`) ||
    (opts.source && new RegExp(`^\\s*(pub )?mod ${rustName};`, "m").test(mod));
  if (taken) throw new Error(`widget "${id}" already exists`);

  const Name = pascal(id);
  const dir = `packages/widgets/src/${id}`;
  const importLine = `import { ${camel(id)}Manifest } from "./${id}/manifest";`;
  const out = {
    [`${dir}/manifest.ts`]: manifestTs(id, Name, opts.source),
    [`${dir}/${Name}.tsx`]: componentTsx(Name, opts.source),
    [`${dir}/${Name}.test.tsx`]: testTsx(id, Name),
  };

  const lines = registry.split("\n");
  const lastImport = lines.map((l) => l.startsWith("import ")).lastIndexOf(true);
  lines.splice(lastImport + 1, 0, importLine);
  const lastEntry = lines.map((l) => /^\s+entry\(/.test(l)).lastIndexOf(true);
  if (lastEntry < 0) throw new Error(`no entry(...) line found in ${REGISTRY}`);
  lines.splice(lastEntry + 1, 0, `  entry(${camel(id)}Manifest),`);
  out[REGISTRY] = lines.join("\n");

  if (opts.source) {
    out[`${dir}/sample.ts`] = sampleTs(id);
    out[`apps/berth/src-tauri/src/sources/${rustName}.rs`] = rustSource(id, Name);
    let next = insertMod(mod, rustName);
    next = atMarker(next, "// new-widget: sources", `        Arc::new(${rustName}::${Name}Source),`, true, SOURCES_MOD);
    out[SOURCES_MOD] = next;
  }
  return out;
}
