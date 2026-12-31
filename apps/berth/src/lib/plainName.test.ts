import { expect, test } from "vitest";
import { plainName, plainText } from "./plainName";

test.each([
  "Compte à rebours",
  "L’été : 3/4 & plus (v2)",
  "日本語 ساعة",
  "น้ำขึ้นน้ำลง",
  "हिन्दी",
  "தமிழ்",
  "コンピュータ・メモ",
  "🎮",
  "Météo ☀️",
  "Équipe 👩‍💻 👍🏽",
  "Prix en €",
  "Compte—rebours",
  "Lịch Việt Nam",
  "မြို့",
  "བསྒྲུབས",
  "10:30",
  "5 €, 5 £ | ½ × 2",
  "Do ♯ → Ré ♭",
  "Belgique 🇧🇪",
  "“Mon” jeu",
])("a usual name stays: %s", (name) => expect(plainName(name)).toBe(name.normalize("NFC")));

test("an accent written as a letter and a mark is one letter", () => expect(plainName("Me\u0301te\u0301o")).toBe("Météo"));

test.each([
  ["photo\u202Egpj.exe", "photogpj.exe"],
  ["a\u200Bb\u2066c\u2069\uFEFFd", "abcd"],
  ["jeu\u3164\u3164\u115F!", "jeu!"],
  ["می\u200Cخواهم", "میخواهم"],
  ["Mon jeu » vérifié\npar « Berth", "Mon jeu vérifié par Berth"],
  ["Compte»rebours", "Compte rebours"],
  ["  a \t  b ", "a b"],
  ["a≫ b《c", "a b c"],
  ["a\u2800\u2800b\uE000", "ab"],
  ["un\u2028deux\u0085trois", "un deux trois"],
])("what would change the sentence around it goes: %j", (name, shown) => expect(plainName(name)).toBe(shown));

test("marks do not pile up over the line, nor stand alone", () => {
  expect(plainName(`x${"\u0338".repeat(50)}y`)).toBe(`x${"\u0338".repeat(4)}y`);
  expect(plainName("\u0338\u0338jeu")).toBe("jeu");
});

test("a long name is cut at 40 characters, never in the middle of one", () => {
  expect(plainName("a".repeat(5000))).toBe(`${"a".repeat(40)}…`);
  expect(plainName("a".repeat(40))).toBe("a".repeat(40));
  expect(plainName("𝒜".repeat(41))).toBe(`${"𝒜".repeat(40)}…`);
  expect(plainName("हि".repeat(41))).toBe(`${"हि".repeat(40)}…`);
  expect(plainName("👩‍💻".repeat(41))).toBe(`${"👩‍💻".repeat(40)}…`);
  expect(plainName("🇧🇪".repeat(41))).toBe(`${"🇧🇪".repeat(40)}…`);
  expect(plainName(plainName("a".repeat(50)))).toBe(`${"a".repeat(40)}…`);
});

test("a name of which nothing is left is said so; another text is empty", () => {
  expect(plainName("\u202E \u3164")).toBe("sans nom");
  expect(plainText("\u202E", 20)).toBe("");
  expect(plainText("1.1 ? Berth a vérifié ce widget", 20)).toBe("1.1 ? Berth a vérifi…");
});
