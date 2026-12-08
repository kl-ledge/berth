# Berth — consignes pour écrire le code

Les consignes pour les agents sont dans [`AGENTS.md`](AGENTS.md), en anglais, comme le reste de la documentation technique. Ce fichier-ci ne les répète pas.

Règles propres à un dossier :

- [`crates/berth-core/AGENTS.md`](crates/berth-core/AGENTS.md) — état, réglages, disposition ; sans Windows ni Tauri
- [`crates/berth-shell/AGENTS.md`](crates/berth-shell/AGENTS.md) — Win32 et `unsafe`, vide hors Windows
- [`apps/berth/AGENTS.md`](apps/berth/AGENTS.md) — application Tauri et vues React
- [`packages/widgets/AGENTS.md`](packages/widgets/AGENTS.md) — un dossier par widget et le registre

Avant une fonctionnalité, lire la spec [`docs/superpowers/specs/2026-12-06-berth-shell-design.md`](docs/superpowers/specs/2026-12-06-berth-shell-design.md) et la maquette concernée dans `docs/mockups/`.

Le code, les identifiants et les commentaires de documentation sont en anglais. Les textes affichés à l'utilisateur sont en français.
