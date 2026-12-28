// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "../actions";
import type { WidgetSize } from "../snapshot";
import { mercedesManifest } from "./manifest";
import { Mercedes } from "./Mercedes";
import { MercedesBar } from "./MercedesBar";
import type { MercedesData } from "./parse";
import { HEAT } from "./PreheatButton";

afterEach(cleanup);

const NOW = new Date(2026, 11, 18, 9, 42);
const ago = (minutes: number) => NOW.getTime() - minutes * 60_000;
const SIZES: WidgetSize[] = ["small", "wide", "large"];

/** The mockup's values: EQA 250+, 72 %, 298 km, charging at 10,4 kW at work. */
const charging: MercedesData = {
  state: "ready",
  car: "EQA 250+",
  soc: 72,
  charge: "charging",
  powerKw: 10.4,
  endTime: "10:49",
  endDay: false,
  rangeKm: 298,
  limit: 100,
  program: "work",
  preheat: "off",
  preheatAvailable: true,
  measuredAt: ago(2),
  fetchedAt: ago(1),
  unreachable: false,
  updatedAt: null,
};
const done: MercedesData = { ...charging, charge: "done", powerKw: null, endTime: null, limit: 80, measuredAt: ago(4) };
const away: MercedesData = { ...charging, charge: "unplugged", powerKw: null, endTime: null, measuredAt: ago(3) };
const stale: MercedesData = { ...away, measuredAt: ago(180) };
const reauth: MercedesData = { ...charging, state: "reauth", preheat: null };
const unset: MercedesData = {
  state: "unset",
  car: "Mercedes",
  soc: null,
  charge: null,
  powerKw: null,
  endTime: null,
  endDay: false,
  rangeKm: null,
  limit: null,
  program: null,
  preheat: null,
  preheatAvailable: false,
  measuredAt: null,
  fetchedAt: null,
  unreachable: false,
  updatedAt: null,
};
const waiting: MercedesData = { ...unset, state: "waiting", car: "EQA 250+" };
const down: MercedesData = { ...waiting, unreachable: true };

function actionsWith(over: Partial<WidgetActions>): WidgetActions {
  return {
    openWidgetSettings: vi.fn(),
    mediaCommand: vi.fn(),
    mediaArt: vi.fn(() => Promise.resolve(null)),
    send: vi.fn(() => Promise.resolve(null)),
    ...over,
  };
}

function show(data: MercedesData | null, size: WidgetSize, actions?: WidgetActions) {
  const tile = <Mercedes size={size} data={data} now={NOW} />;
  return render(actions ? <WidgetActionsContext.Provider value={actions}>{tile}</WidgetActionsContext.Provider> : tile);
}

const gauge = (container: HTMLElement) => container.querySelector<HTMLElement>("[data-gauge]")!;

describe("charging", () => {
  test("small shows the charge, the label and the end", () => {
    show(charging, "small");
    expect(screen.getByText("EQA 250+")).toBeTruthy();
    expect(screen.getByText("72 %")).toBeTruthy();
    expect(screen.getByText("En charge").style.color).toBe("var(--at-coral)");
    expect(screen.getByText("Pleine à 10:49")).toBeTruthy();
    expect(screen.queryByText("298 km")).toBeNull();
  });

  test("wide adds the power, the range and the age", () => {
    const { container } = show(charging, "wide");
    expect(screen.getByText("72 %").style.fontSize).toBe("40px");
    expect(screen.getByText("En charge")).toBeTruthy();
    expect(screen.getByText("10,4 kW")).toBeTruthy();
    expect(screen.getByText("298 km")).toBeTruthy();
    expect(screen.getByText("Pleine à 10:49")).toBeTruthy();
    expect(screen.getByText("il y a 2 min")).toBeTruthy();
    expect(gauge(container).style.background).toBe("var(--at-coral)");
    expect(gauge(container).parentElement!.style.height).toBe("8px");
  });

  test("large shows the four pairs", () => {
    const { container } = show(charging, "large");
    expect(screen.getByText("72 %").style.fontSize).toBe("56px");
    for (const text of ["298 km", "Autonomie", "10:49", "Pleine à", "100 %", "Limite de charge", "Travail", "Programme", "10,4 kW"]) {
      expect(screen.getByText(text)).toBeTruthy();
    }
    expect(gauge(container).parentElement!.style.height).toBe("10px");
    expect(container.querySelector("[data-limit]")).toBeNull();
  });

  test("a charge ending tomorrow says so", () => {
    show({ ...charging, endDay: true }, "small");
    expect(screen.getByText("Pleine demain à 10:49")).toBeTruthy();
    cleanup();
    show({ ...charging, endDay: true }, "large");
    expect(screen.getByText("Pleine demain à")).toBeTruthy();
  });

  test("the large tile shrinks the figure at 100 %", () => {
    show({ ...charging, soc: 100 }, "large");
    expect(screen.getByText("100 %", { selector: "div" }).style.fontSize).toBe("50px");
  });

  test("a low battery stays coral while it charges", () => {
    const { container } = show({ ...charging, soc: 12 }, "small");
    expect(gauge(container).style.background).toBe("var(--at-coral)");
    expect(gauge(container).parentElement!.style.height).toBe("6px");
    expect(screen.getByText("12 %").style.fontSize).toBe("34px");
  });
});

describe("done", () => {
  test("the gauge and the label turn green, the limit shows on the gauge", () => {
    const { container } = show(done, "wide");
    expect(screen.getByText("Charge terminée").style.color).toBe("var(--success)");
    expect(screen.getByText("Branchée")).toBeTruthy();
    expect(gauge(container).style.background).toBe("var(--success)");
    expect(container.querySelector<HTMLElement>("[data-limit]")!.style.left).toBe("calc(80% - 1px)");
  });

  test("small shows the label and the range", () => {
    show(done, "small");
    expect(screen.getByText("Charge terminée").style.color).toBe("var(--success)");
    expect(screen.getByText("298 km")).toBeTruthy();
  });

  test("large shows no end and the limit", () => {
    show(done, "large");
    expect(screen.getByText("—")).toBeTruthy();
    expect(screen.getByText("Fin de charge")).toBeTruthy();
    expect(screen.getByText("80 %")).toBeTruthy();
  });
});

describe.each(SIZES)("unplugged, %s", (size) => {
  test("shows no state label and the range", () => {
    const { container } = show(away, size);
    expect(screen.queryByText("Débranchée")).toBeNull();
    expect(screen.queryByText("En charge")).toBeNull();
    expect(screen.queryByText("Branchée")).toBeNull();
    expect(screen.getByText("298 km")).toBeTruthy();
    expect(gauge(container).style.background).toBe("var(--at-coral)");
  });
});

test("unplugged under 20 %, the gauge turns amber", () => {
  const { container } = show({ ...away, soc: 15 }, "small");
  expect(gauge(container).style.background).toBe("var(--warning)");
});

describe.each(SIZES)("stale, %s", (size) => {
  test("the age reads in amber", () => {
    show(stale, size);
    expect(screen.getByText("Relevé il y a 3 h").style.color).toBe("var(--warning)");
  });
});

describe.each<WidgetSize>(["wide", "large"])("the car's last update, %s", (size) => {
  test("gives the age, not the date the battery last changed", () => {
    // The soc kept its date of the evening before; the car sent other values 4 min ago.
    show({ ...away, measuredAt: ago(16 * 60), updatedAt: ago(4) }, size);
    expect(screen.getByText("il y a 4 min").style.color).toBe("");
    expect(screen.queryByText(/Relevé il y a/)).toBeNull();
  });

  test("past an hour, reads in amber", () => {
    show({ ...away, measuredAt: ago(16 * 60), updatedAt: ago(4 * 60) }, size);
    expect(screen.getByText("Relevé il y a 4 h").style.color).toBe("var(--warning)");
  });
});

test("the small tile tells a stale car by its last update", () => {
  show({ ...away, measuredAt: ago(16 * 60), updatedAt: ago(4) }, "small");
  expect(screen.queryByText(/Relevé il y a/)).toBeNull();
});

test("a recent reading keeps the small tile free of an age", () => {
  show(away, "small");
  expect(screen.queryByText("il y a 3 min")).toBeNull();
  cleanup();
  show(away, "wide");
  expect(screen.getByText("il y a 3 min").style.color).toBe("");
});

describe.each(SIZES)("unset, %s", (size) => {
  test.each([
    ["the unset view", unset],
    ["no view yet", null],
  ])("%s asks to sign in, which opens the settings", (_name, data) => {
    const openWidgetSettings = vi.fn();
    show(data, size, actionsWith({ openWidgetSettings }));
    expect(screen.getByText("Mercedes")).toBeTruthy();
    expect(screen.getByText("Pas connecté")).toBeTruthy();
    expect(screen.getByText("Connecte ton compte Mercedes me.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Préchauffer" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Se connecter…" }));
    expect(openWidgetSettings).toHaveBeenCalledTimes(1);
  });
});

describe("waiting", () => {
  test.each<WidgetSize>(["wide", "large"])("%s names the car, shows no value and waits for the first reading", (size) => {
    const { container } = show(waiting, size);
    expect(screen.getByText("EQA 250+")).toBeTruthy();
    expect(screen.getByText("— %")).toBeTruthy();
    expect(screen.getByText("Relevé en attente…").style.color).toBe("var(--at-ink2)");
    expect(screen.getByText("Premier relevé en cours")).toBeTruthy();
    expect(gauge(container).style.width).toBe("0%");
    expect(screen.queryByText("Pas connecté")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });

  test("small says it in short", () => {
    show(waiting, "small");
    expect(screen.getByText("— %")).toBeTruthy();
    expect(screen.getByText("En attente…")).toBeTruthy();
    expect(screen.getByText("Premier relevé")).toBeTruthy();
    expect(screen.queryByRole("button")).toBeNull();
  });

  test("large shows dashes for the four pairs", () => {
    show(waiting, "large");
    expect(screen.getAllByText("—")).toHaveLength(4);
    expect(screen.getByText("Autonomie")).toBeTruthy();
  });

  test.each<WidgetSize>(["wide", "large"])("%s says in amber that Mercedes did not answer", (size) => {
    show(down, size);
    expect(screen.getByText("Pas de réponse").style.color).toBe("var(--warning)");
    expect(screen.getByText("Nouvel essai dans 5 min")).toBeTruthy();
  });

  test("small says it in short, in amber", () => {
    show(down, "small");
    expect(screen.getByText("Pas de réponse").style.color).toBe("var(--warning)");
    expect(screen.getByText("Essai dans 5 min")).toBeTruthy();
  });
});

describe("reauth", () => {
  test.each<WidgetSize>(["wide", "large"])("%s keeps the last values and asks to sign in again in amber", (size) => {
    show(reauth, size);
    expect(screen.getByText("72 %")).toBeTruthy();
    expect(screen.getByText("Reconnecte-toi").style.color).toBe("var(--warning)");
    expect(screen.queryByText("il y a 2 min")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });

  test("small keeps the figure and offers to sign in", () => {
    const openWidgetSettings = vi.fn();
    show(reauth, "small", actionsWith({ openWidgetSettings }));
    expect(screen.getByText("72 %")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Préchauff/ })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Se connecter…" }));
    expect(openWidgetSettings).toHaveBeenCalledTimes(1);
  });
});

describe("preheat button", () => {
  test.each([
    ["off", "Préchauffer", { on: true }],
    ["failed", "La voiture n'a pas répondu. Cliquer pour réessayer", { on: true }],
    ["on", "Préchauffage en cours. Cliquer pour l'arrêter", { on: false }],
  ] as const)("%s reads « %s » and sends %o", (preheat, label, payload) => {
    const send = vi.fn(() => Promise.resolve(null));
    show({ ...charging, preheat }, "small", actionsWith({ send }));
    const button = screen.getByRole("button", { name: label });
    expect(button.getAttribute("title")).toBe(label);
    expect(button.dataset.preheat).toBe(preheat);
    fireEvent.click(button);
    expect(send).toHaveBeenCalledWith("preheat", payload);
  });

  test("while sending it waits and sends nothing", () => {
    const send = vi.fn(() => Promise.resolve(null));
    show({ ...charging, preheat: "sending" }, "wide", actionsWith({ send }));
    const button = screen.getByRole("button", { name: "Envoi à la voiture…" });
    fireEvent.click(button);
    expect(send).not.toHaveBeenCalled();
  });

  test("an unknown preheat state reads as off", () => {
    show({ ...charging, preheat: null }, "large");
    expect(screen.getByRole("button", { name: "Préchauffer" })).toBeTruthy();
  });

  test("only the on state is pressed", () => {
    show({ ...charging, preheat: "on" }, "small");
    expect(screen.getByRole("button").getAttribute("aria-pressed")).toBe("true");
    cleanup();
    show(charging, "small");
    expect(screen.getByRole("button").getAttribute("aria-pressed")).toBeNull();
  });

  test("a refused send does not throw", async () => {
    const send = vi.fn(() => Promise.reject(new Error("refusé")));
    show(charging, "small", actionsWith({ send }));
    fireEvent.click(screen.getByRole("button", { name: "Préchauffer" }));
    await Promise.resolve();
    expect(send).toHaveBeenCalledTimes(1);
  });

  test.each(SIZES)("is absent in %s when preheating is not available", (size) => {
    show({ ...charging, preheatAvailable: false }, size);
    expect(screen.queryByRole("button")).toBeNull();
  });
});

describe("bar view", () => {
  const bar = (data: MercedesData | null) => render(<MercedesBar data={data} now={NOW} />);

  test("charging shows the car, the charge and the end", () => {
    bar(charging);
    expect(screen.getByText("EQA 250+ 72 %")).toBeTruthy();
    expect(screen.getByText("· pleine à 10:49")).toBeTruthy();
  });

  test("a charge ending tomorrow says so", () => {
    bar({ ...charging, endDay: true });
    expect(screen.getByText("· pleine demain à 10:49")).toBeTruthy();
  });

  test("done shows « charge terminée » in green", () => {
    bar(done);
    expect(screen.getByText("· charge terminée").style.color).toBe("var(--success)");
  });

  test("unplugged shows the range", () => {
    bar(away);
    expect(screen.getByText("EQA 250+ 72 %")).toBeTruthy();
    expect(screen.getByText("· 298 km")).toBeTruthy();
  });

  test("preheating adds the coral heat icon", () => {
    const { container } = bar({ ...away, preheat: "on" });
    expect(container.querySelector<HTMLElement>("[data-heat]")!.style.color).toBe("var(--at-coral)");
    cleanup();
    const off = bar(away);
    expect(off.container.querySelector("[data-heat]")).toBeNull();
  });

  test.each([
    ["the unset view", unset],
    ["no view yet", null],
  ])("%s reads « Mercedes · pas connecté »", (_name, data) => {
    bar(data);
    expect(screen.getByText("Mercedes · pas connecté")).toBeTruthy();
  });

  test("waiting names the car and waits, or says in amber that Mercedes does not answer", () => {
    bar(waiting);
    expect(screen.getByText("EQA 250+")).toBeTruthy();
    expect(screen.getByText("· relevé en attente…")).toBeTruthy();
    cleanup();
    bar(down);
    expect(screen.getByText("· Mercedes ne répond pas").style.color).toBe("var(--warning)");
  });
});

describe("manifest", () => {
  test("names the widget and its bar line", () => {
    expect(mercedesManifest.kind).toBe("mercedes");
    expect(mercedesManifest.name).toBe("Mercedes");
    expect(mercedesManifest.description).toBe("La batterie et la charge de ta voiture électrique Mercedes.");
    expect(mercedesManifest.source({} as never)).toBe("Service Mercedes me");
    expect(mercedesManifest.settingsPage).toBe("mercedes");
    expect(mercedesManifest.sizes).toEqual(["small", "wide", "large"]);
    expect(mercedesManifest.barHint).toBe("Batterie et charge de la voiture");
    expect(mercedesManifest.Bar).toBe(MercedesBar);
    expect(mercedesManifest.barHidden?.(null)).toBe(false);
    expect(mercedesManifest.barHidden?.(charging)).toBe(false);
  });

  test("reads its own entry of the snapshot", () => {
    expect(mercedesManifest.select({ widgets: { mercedes: charging } } as never)).toEqual(charging);
    expect(mercedesManifest.select({ widgets: {} } as never)).toBeNull();
  });

  test("the bar menu offers the preheat in its four looks", () => {
    const menu = mercedesManifest.barMenu!;
    expect(menu({ ...charging, preheat: "off" })).toEqual([{ label: "Préchauffer", action: "preheat", payload: { on: true }, glyph: HEAT }]);
    expect(menu({ ...charging, preheat: null })).toEqual([{ label: "Préchauffer", action: "preheat", payload: { on: true }, glyph: HEAT }]);
    expect(menu({ ...charging, preheat: "sending" })).toEqual([{ label: "Envoi à la voiture…", action: "preheat", disabled: true }]);
    expect(menu({ ...charging, preheat: "on" })).toEqual([
      { label: "Arrêter le préchauffage", action: "preheat", payload: { on: false }, glyph: HEAT },
    ]);
    expect(menu({ ...charging, preheat: "failed" })).toEqual([
      { label: "Réessayer le préchauffage", action: "preheat", payload: { on: true }, glyph: HEAT },
    ]);
  });

  test("the bar menu is empty without a car to preheat", () => {
    const menu = mercedesManifest.barMenu!;
    expect(menu(waiting)).toEqual([]);
    expect(menu(down)).toEqual([]);
    expect(menu(null)).toEqual([]);
    expect(menu(unset)).toEqual([]);
    expect(menu(reauth)).toEqual([]);
    expect(menu({ ...charging, preheatAvailable: false })).toEqual([]);
  });
});

test.each(SIZES)("the gauge is marked as a track in the %s size", (size) => {
  show(charging, size);
  expect(document.querySelector("[data-gauge]")?.parentElement?.className).toBe("berth-track");
});
