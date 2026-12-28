import { expect, test } from "vitest";
import { glassCaption } from "./glassCaption";

const none = { topbar: false, widgets: false, dock: false };
const START = "0 : opaque. 100 : translucide. ";

test.each([
  [none, "S'applique à toutes les fenêtres de Berth."],
  [{ ...none, dock: true }, "Règle la barre du haut, les widgets, les menus et les fenêtres de Berth."],
  [{ ...none, topbar: true }, "Règle les widgets, le dock, les menus et les fenêtres de Berth."],
  [{ ...none, topbar: true, dock: true }, "Règle les widgets, les menus et les fenêtres de Berth."],
  [{ topbar: true, widgets: true, dock: true }, "Règle les menus et les fenêtres de Berth."],
  [{ ...none, widgets: true }, "Règle la barre du haut, le dock, les menus et les fenêtres de Berth."],
  [{ ...none, topbar: true, widgets: true }, "Règle le dock, les menus et les fenêtres de Berth."],
  [{ ...none, widgets: true, dock: true }, "Règle la barre du haut, les menus et les fenêtres de Berth."],
])("the caption names what the slider still drives: %o", (bare, end) => {
  expect(glassCaption(bare)).toBe(START + end);
});
