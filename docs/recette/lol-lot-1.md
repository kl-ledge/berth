# Recette du widget League of Legends, lot 1 (profil)

Date : 2026-12-12. Branche `feat/lol-widget`, spec `docs/superpowers/specs/2026-12-12-lol-widget-design.md`.

**Commit à tester : `5771915`** (dernier commit de code de la branche, après la vague de corrections de la revue ; le commit de cette note peut venir après).

**Le banc n'a pas été passé.** Aucune des treize vérifications de la section « À passer sur la machine du propriétaire » n'a été lancée : cette note a été écrite sans lancer Berth, sans client League et sans réseau. Les cases sont vides tant que le propriétaire n'a pas vu le résultat de ses yeux ; aucun résultat n'est écrit ici qui n'ait été observé.

## Ce qui a été lancé

Depuis WSL, sur l'arbre de la branche, le 2026-12-12.

| Vérification | Résultat |
|---|---|
| `tools/check.sh` en entier (fmt, clippy `-D warnings`, `cargo test --workspace` sur Windows via `berth-win` ; `tsc`, ESLint, `pnpm format:check`, Vitest, tests des outils, `release-version --check`) | passe, sortie 0, 45 s. Rust : 244 + 433 + 1 + 1 + 307 tests réussis (8 ignorés, le banc), 0 échec. Vitest : `packages/widgets` 177 tests (23 fichiers), `apps/berth` 332 tests (53 fichiers). Outils : 25 tests. |
| `pnpm --filter @berth/app build` | passe |
| `tools/check.sh` en entier, après la vague de corrections de la revue (arbre de `5771915` plus la documentation) | passe, sortie 0. Rust : 249 + 437 + 1 + 1 + 307 tests réussis (8 ignorés, le banc), 0 échec. Vitest : `packages/widgets` 187 tests (23 fichiers), `apps/berth` 332 tests (53 fichiers). Outils : 25 tests. |
| `node tools/render/shot.cjs <sortie> dark 100 lol`, puis `light` | six PNG (small, wide, large, sombre et clair) de l'état vide (`unset`) : le texte « Ouvrir le client League of Legends une fois pour lier le profil. » tient dans chaque taille, sans débordement. |
| `node tools/render/shot.cjs <sortie> dark\|light 100 lol profile\|apex` (après la vague de corrections) | douze PNG du profil rempli, données fictives (« Joueur1 ») : Émeraude IV 64 LP client ouvert, et Grand Maître 412 LP client fermé depuis la veille (« Vu hier à 22:47 »). Les libellés de rang tiennent dans chaque taille ; les champions s'affichent en initiales, le rendu ne sert pas d'image. |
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
- [ ] **7. Client lancé pendant que Berth tourne.** Berth ouvert avec une tuile, client fermé, puis lancer le client et se connecter. À noter : le temps entre la connexion et la tuile à jour (nom du joueur au lieu de « Vu … »), et, dans le journal `Berth-dev\run\`, les lignes `lol: client found, route … refused` / `lol: route … refused` : quelles routes, pendant combien de temps. Attendu : une nouvelle tentative à 5, 15, 30 puis 60 s, pas 5 minutes.
- [ ] **8. Compte non classé ou en placements.** Avec un compte sans rang en solo et en flex (ou en placements). À voir : « Non classé » dans chaque taille, sans « 0 LP » ni libellé vide ; sans partie dans la file, les parties de toutes les files.
- [ ] **9. Client relancé avec un autre compte.** Client ouvert, tuile à jour ; quitter le client, le relancer aussitôt avec un autre compte. À voir : la tuile passe au nouveau compte sans attendre 5 minutes.
- [ ] **10. Icônes qui arrivent.** Client fermé et pas d'icône en cache (dossier `Berth-dev\lol\images\` vidé), passer une tuile en grande taille : initiales. Ouvrir le client. À voir : les icônes de champions apparaissent dès que la tuile est à jour, sans retirer la tuile.
- [ ] **11. Tuile retirée.** Retirer la dernière tuile `lol`, le client ouvert. À voir : plus aucune requête vers le client (aucune nouvelle ligne `lol:` dans le journal, et, si l'outil est à portée, plus de connexion de Berth vers le port du `lockfile`).
- [ ] **12. Après une partie classée.** Jouer une partie classée, revenir au client. À voir : rang et LP à jour au plus 5 minutes après la fin de la partie ; le lot 1 ne relit pas le profil à la sortie de partie, ce retard est attendu.
- [ ] **13. Fin de banc.** `tools/win/berth-win stop`, puis `berth.exe --restore` du build debug : la barre des tâches de Windows revient.

Résultats, dates, build testé et anomalies : à écrire ici par le propriétaire.
