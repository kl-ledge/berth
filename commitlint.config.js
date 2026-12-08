// Conventional Commits as the history already writes them: English,
// lowercase type, no scope (`feat: …`, never `feat(x): …`).
export default {
  extends: ["@commitlint/config-conventional"],
  // Local merges are written `Merge <branch>: <what it brings>`, which the
  // default merge patterns of commitlint do not recognise.
  ignores: [(message) => message.startsWith("Merge ")],
  rules: {
    "scope-empty": [2, "always"],
    // A subject may open on a proper noun (`ADR 0010 …`, `Windows …`).
    "subject-case": [0],
  },
};
