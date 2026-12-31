import { expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isExternalLive } from "./externalGuards";
import { isSnapshot } from "./snapshotGuards";

const good = {
  id: "countdown",
  name: "Compte à rebours",
  description: "Les jours.",
  version: null,
  author: null,
  icon: null,
  sizes: ["1x1", "1x4"],
  sizeRange: { min: "1x1", max: "4x4" },
  settings: [{ id: "on", label: "Actif", menu: true, type: "toggle", default: false }],
  hidden: ["on"],
  note: "Rien ne part sur Internet.",
  values: { on: false },
  given: { on: false },
  access: { program: "jeu.exe", settings: ["place:lieu"], version: null },
  allowed: false,
  allowedBefore: false,
  replaced: false,
  keepsSecrets: false,
  program: { state: "stopped", message: "Non." },
  bar: null,
  error: null,
  revision: 1,
};
const withExternal = (external: unknown) => ({ ...fixture, external });

test("the fixture's installed widgets pass the check", () => {
  expect(isSnapshot(fixture)).toBe(true);
  expect(fixture.external.map((widget) => widget.id)).toEqual(["countdown", "Brouillon"]);
});

test("the installed widgets are required and each needs its id", () => {
  expect(isSnapshot(withExternal([good]))).toBe(true);
  expect(isSnapshot(withExternal(undefined))).toBe(false);
  const anonymous: Partial<typeof good> = { ...good };
  delete anonymous.id;
  expect(isSnapshot(withExternal([anonymous]))).toBe(false);
});

test("a setting says what it has and a list of sizes has no range", () => {
  const settings = [
    { id: "n", label: "Rayon", menu: false, type: "number", default: 2, min: 0, max: 4, slider: true, step: 2, unit: "km", help: "Autour." },
    { id: "on", label: "Actif", menu: false, type: "toggle", default: true, when: { n: 2 } },
  ];
  expect(isSnapshot(withExternal([{ ...good, settings, sizeRange: null, note: null, hidden: [] }]))).toBe(true);
});

test("a malformed installed widget fails the check", () => {
  const setting = good.settings[0]!;
  const number = { ...setting, type: "number", default: 1 };
  for (const over of [
    { sizes: ["huge"] },
    { sizes: ["small"] },
    { revision: "1" },
    { values: null },
    { given: undefined },
    { settings: [{ ...setting, type: "place", default: "Lyon" }] },
    { settings: [{ ...setting, type: "info" }] },
    { settings: [{ ...setting, type: "choice", default: null, options: [] }] },
    { settings: [{ ...setting, type: "choice", default: "a", options: [], optionsFrom: "cars" }] },
    { error: undefined },
    { settings: [{ ...setting, type: "colour" }] },
    { settings: [{ ...setting, type: "secret", optional: "yes" }] },
    { settings: [{ ...setting, type: "choice" }] },
    { settings: [{ ...setting, help: 1 }] },
    { settings: [{ ...setting, when: "on" }] },
    { settings: [{ ...setting, when: ["on"] }] },
    { settings: [{ ...number, slider: "yes" }] },
    { settings: [{ ...number, step: "1" }] },
    { settings: [{ ...number, unit: 1 }] },
    { hidden: undefined },
    { allowed: undefined },
    { allowedBefore: undefined },
    { replaced: undefined },
    { keepsSecrets: undefined },
    { program: undefined },
    { program: { state: "autre" } },
    { program: { state: "stopped" } },
    { access: undefined },
    { access: { program: 1, settings: [], version: null } },
    { access: { program: null, settings: [1], version: null } },
    { hidden: [1] },
    { note: undefined },
    { sizeRange: undefined },
    { sizeRange: { min: "1x1" } },
    { sizeRange: { min: "1x1", max: "large" } },
  ]) {
    expect(isSnapshot(withExternal([{ ...good, ...over }]))).toBe(false);
  }
});

test("a widget's line in the bar passes with each of its states, and not when malformed", () => {
  const line = {
    parts: [
      { icon: "M0 0z", tone: "accent" },
      { text: "44 j", tone: "normal", strong: true, shrink: false },
      { badge: "2", tone: "error" },
    ],
    title: "Avant les vacances",
    menu: [{ label: "Ouvrir", action: "open", payload: null, icon: null, disabled: false }],
  };
  const bar = { hint: "Les jours", state: { kind: "shown", line }, flashes: 0, attempt: 0 };
  const passes = (value: unknown) => isSnapshot(withExternal([{ ...good, bar: value }]));
  for (const value of [null, bar, ...["waiting", "hidden", "stopped"].map((kind) => ({ ...bar, state: { kind } }))]) expect(passes(value)).toBe(true);
  const withLine = (over: object) => ({ ...bar, state: { kind: "shown", line: { ...line, ...over } } });
  for (const wrong of [
    undefined,
    "44 j",
    { ...bar, hint: undefined },
    { ...bar, flashes: "1" },
    { ...bar, attempt: undefined },
    { ...bar, state: { kind: "shown" } },
    { ...bar, state: { kind: "odd" } },
    withLine({ title: undefined }),
    withLine({ parts: [{ text: "44 j", tone: "normal" }] }),
    withLine({ parts: [{ text: "44 j", tone: "red", strong: false, shrink: false }] }),
    withLine({ parts: [{ tone: "normal" }] }),
    withLine({ menu: [{ label: "Ouvrir" }] }),
  ])
    expect(passes(wrong)).toBe(false);
});

test("what a program gives its settings page is lists and lines", () => {
  const cars = [{ value: "a", label: "A" }];
  const last = { text: "il y a 2 min", tone: "soft" };
  expect(isExternalLive({ widget: "voiture", options: { cars, trips: [] }, info: { last }, accounts: { compte: "moi" } })).toBe(true);
  expect(isExternalLive({ options: {}, info: {}, accounts: {} })).toBe(true);
  for (const bad of [
    null,
    { options: {}, accounts: {} },
    { info: {}, accounts: {} },
    { options: {}, info: {} },
    { options: {}, info: {}, accounts: { compte: 1 } },
    { options: { cars: [{ value: "a" }] }, info: {}, accounts: {} },
    { options: {}, info: { last: "a" }, accounts: {} },
    { options: {}, info: { last: { ...last, tone: "red" } }, accounts: {} },
  ]) {
    expect(isExternalLive(bad)).toBe(false);
  }
});

/** The same as in `values/tests.rs`, which writes them. */
test("what a program brings to the settings passes the check", () => {
  const settings = [
    { type: "place", default: null },
    { type: "place", default: "weather" },
    { type: "choice", default: null, options: [], optionsFrom: "cars" },
    { type: "info", from: "last" },
    { type: "secret" },
    { type: "secret", optional: true },
    { type: "account", fields: ["email", "password"] },
  ].map((kind) => ({ id: "a", label: "A", menu: false, ...kind }));
  expect(isSnapshot(withExternal([{ ...good, settings }]))).toBe(true);
});

test("an account asks for fields that Berth knows", () => {
  for (const fields of [undefined, [], ["pin"], "email"]) {
    const settings = [{ id: "a", label: "A", menu: false, type: "account", fields }];
    expect(isSnapshot(withExternal([{ ...good, settings }]))).toBe(false);
  }
});
