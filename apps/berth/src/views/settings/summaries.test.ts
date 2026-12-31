import { describe, expect, it } from "vitest";
import { partSummary, shownBarKinds } from "./summaries";
import { settingsWith, snapshot } from "./testing";

const withSettings = (changes: Parameters<typeof settingsWith>[0]) => ({ ...snapshot, settings: settingsWith(changes) });

const together = { mode: "together", all: 0, topbar: 0, widgets: 0, dock: 0, windows: 0 } as const;

describe("summaries", () => {
  it("the fixture's summaries", () => {
    expect(partSummary("appearance", snapshot)).toBe("Auto · Opaque");
    expect(partSummary("topbar", snapshot)).toBe("100 % · 3 widgets");
    expect(partSummary("dock", snapshot)).toBe("100 %");
    expect(partSummary("widgets", snapshot)).toBe("5 sur le bureau");
    expect(partSummary("windows", snapshot)).toBe("marge 10 px");
    expect(partSummary("general", snapshot)).toBe("au démarrage");
    expect(partSummary("about", snapshot)).toBe("0.1.0");
    for (const page of ["weather", "aircraft", "lol"] as const) expect(partSummary(page, snapshot)).toBe("");
  });

  it("appearance names the theme and the transparency", () => {
    expect(partSummary("appearance", withSettings({ theme: "dark", transparency: { ...together, all: 40 } }))).toBe("Sombre · Transparence 40 %");
    expect(partSummary("appearance", withSettings({ theme: "light", transparency: { ...together, all: 100 } }))).toBe("Clair · Sans fond");
    expect(partSummary("appearance", withSettings({ theme: "dark", transparency: { ...together, mode: "separate" } }))).toBe(
      "Sombre · Transparence par partie",
    );
  });

  it("the top bar counts only the widgets it can show", () => {
    expect(partSummary("topbar", withSettings({ barWidgets: ["music"] }))).toBe("100 % · 1 widget");
    expect(partSummary("topbar", withSettings({ barWidgets: [] }))).toBe("100 % · aucun widget");
    expect(partSummary("topbar", withSettings({ barWidgets: ["music", "nope"] as never }))).toBe("100 % · 1 widget");
    expect(partSummary("topbar", withSettings({ barPct: 125 }))).toBe("125 % · 3 widgets");
    expect(shownBarKinds(withSettings({ barWidgets: ["music", "nope"] as never }))).toEqual(["music"]);
  });

  it("the top bar counts the installed widgets too, but not one in error", () => {
    const chosen = withSettings({ barWidgets: ["music", "countdown", snapshot.external[1]!.id] });
    expect(shownBarKinds(chosen)).toEqual(["music", "countdown"]);
    expect(partSummary("topbar", chosen)).toBe("100 % · 2 widgets");
    expect(partSummary("topbar", { ...chosen, external: [] })).toBe("100 % · 1 widget");
  });

  it("the dock says masqué only when it always hides", () => {
    expect(partSummary("dock", withSettings({ dockHide: "always" }))).toBe("100 % · masqué");
    expect(partSummary("dock", withSettings({ dockHide: "touching" }))).toBe("100 %");
  });

  it("widgets count the tiles and say when they are locked", () => {
    expect(partSummary("widgets", withSettings({ locked: true }))).toBe("5 sur le bureau · verrouillés");
    expect(partSummary("widgets", { ...withSettings({ locked: true }), tiles: snapshot.tiles.slice(0, 1) })).toBe("1 sur le bureau · verrouillé");
    expect(partSummary("widgets", { ...withSettings({ locked: true }), tiles: [] })).toBe("aucun sur le bureau");
  });

  it("windows and general", () => {
    expect(partSummary("windows", withSettings({ windowGap: 0 }))).toBe("marge 0 px");
    expect(partSummary("general", withSettings({ autostart: false }))).toBe("manuel");
  });
});
