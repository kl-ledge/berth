# Recette du widget League of Legends, lot 1 (profil)

Date : 2026-12-12. Branche `feat/lol-widget`, spec `docs/superpowers/specs/2026-12-12-lol-widget-design.md`.

**Le banc n'a pas été passé.** Aucune des sept vérifications de la section « À passer sur la machine du propriétaire » n'a été lancée : cette note a été écrite sans lancer Berth, sans client League et sans réseau. Les cases sont vides tant que le propriétaire n'a pas vu le résultat de ses yeux ; aucun résultat n'est écrit ici qui n'ait été observé.

## Ce qui a été lancé

Depuis WSL, sur l'arbre de la branche, le 2026-12-12.

| Vérification | Résultat |
|---|---|
| `tools/check.sh` en entier (fmt, clippy `-D warnings`, `cargo test --workspace` sur Windows via `berth-win` ; `tsc`, ESLint, `pnpm format:check`, Vitest, tests des outils, `release-version --check`) | passe, sortie 0, 45 s. Rust : 244 + 433 + 1 + 1 + 307 tests réussis (8 ignorés, le banc), 0 échec. Vitest : `packages/widgets` 177 tests (23 fichiers), `apps/berth` 332 tests (53 fichiers). Outils : 25 tests. |
| `pnpm --filter @berth/app build` | passe |
| `node tools/render/shot.cjs <sortie> dark 100 lol`, puis `light` | six PNG (small, wide, large, sombre et clair). Le script ne rend que l'état vide (`unset`), limite connue : le texte « Ouvrir le client League of Legends une fois pour lier le profil. » tient dans chaque taille, sans débordement. Aucun rendu du profil rempli. |
| `node tools/render/settings.cjs <sortie> dark` | la page « League of Legends » apparaît dans la barre latérale sous « Avions », avec la ligne « File classée » et le sélecteur Solo / Flex (Solo actif). |

Les images restent hors dépôt.

## À passer sur la machine du propriétaire

Build de développement (`tools/win/berth-win tauri build --debug`, puis `tools/win/berth-win run`), une tuile de chaque taille. Chaque case est à cocher par le propriétaire ; elles sont toutes **non passées**.

- [ ] **1. Client fermé, sans cache.** Pas de dossier `%LOCALAPPDATA%\Berth-dev\lol\`. À voir : chaque tuile dit « Ouvrir le client League of Legends une fois pour lier le profil. », sans erreur.
- [ ] **2. Client ouvert.** À voir : rang, LP et parties conformes à ce que le client affiche ; icônes de champions présentes. L'emblème de rang n'est pas attendu : le client n'en sert aucun (écart connu avec la maquette, voir la spec).
- [ ] **3. Réglages, « League of Legends », « Flex ».** À voir : les tuiles passent à la file Flex sans attendre le client, puis reviennent en Solo.
- [ ] **4. Client fermé.** À voir : « Vu à … » (date du relevé) en large et en grande, les images de champions toujours là.
- [ ] **5. Berth redémarré, client fermé.** À voir : le même affichage qu'en 4, lu depuis le cache.
- [ ] **6. Secrets.** Dans `%LOCALAPPDATA%\Berth-dev\run\` : le journal ne contient pas le mot de passe du `lockfile` ; `Berth-dev\lol\profile.json` non plus (chercher le mot de passe lu dans le `lockfile` du client, sans le recopier ici).
- [ ] **7. Fin de banc.** `tools/win/berth-win stop`, puis `berth.exe --restore` du build debug : la barre des tâches de Windows revient.

Résultats, dates, build testé et anomalies : à écrire ici par le propriétaire.
