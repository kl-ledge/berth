# Berth — consignes pour écrire le code

Berth remplace la barre des tâches de Windows 11 par une barre en haut, un dock en bas et des widgets sur le bureau. Avant toute tâche, lire la spec `docs/superpowers/specs/2026-12-06-berth-shell-design.md` et ouvrir la maquette concernée dans `docs/mockups/`.

Le code, les identifiants et les commentaires de documentation sont en anglais. Les textes affichés à l'utilisateur sont en français.

## Architecture

```
crates/berth-shell     Windows uniquement, sans Tauri : écrans, espace réservé, barre native, couche bureau
crates/berth-core      état, réglages, disposition des widgets (`berth-core::layout`) ; aucune dépendance à Windows ni à Tauri
apps/berth/src-tauri   l'application : relie berth-shell et berth-core aux fenêtres, commandes minces
apps/berth/src         vues React : barre, dock, widgets, centre de contrôle, réglages
packages/widgets       un dossier par widget + le registre
```

Règles qui ne se discutent pas :

1. Un seul processus Rust détient l'état. Les vues l'affichent et envoient des commandes ; elles ne gardent aucune vérité.
2. Les données vont dans un seul sens : Rust publie un instantané typé, la vue le rend, la vue renvoie une intention (`set_dock_size`, `move_widget`…).
3. Tout `unsafe` et tout appel Win32 vivent dans `berth-shell`, derrière une interface sûre. Aucun `unsafe` ailleurs.
4. `berth-core` se teste sans Windows, sans Tauri et sans navigateur.
5. Une commande Tauri fait trois choses au plus : valider, appeler le cœur, renvoyer le résultat. Pas de logique dedans.
6. Un fichier a un seul rôle. Au-delà d'environ 300 lignes, il se découpe.
7. Les réglages ont un schéma typé et versionné, avec migration d'une version à la suivante.
8. Windows ne reste jamais sans barre des tâches : restauration à la sortie, au plantage (processus de garde) et au démarrage suivant.
9. Jamais de `SetWindowRgn` sur une fenêtre de Berth.
10. Les prototypes (`berth-trial`, `quai-spike`) sont jetables : on y lit ce qui a été appris, on n'en copie pas le code.

## Widgets

Ajouter un widget = créer un dossier dans `packages/widgets/<id>/` et l'inscrire sur une ligne du registre. Rien d'autre ne change.

Un widget fournit :

- un manifeste : identifiant, nom affiché, tailles permises en modules de grille, réglages par défaut ;
- un composant React qui reçoit ses données et ses réglages en props ;
- au besoin une source de données déclarée, servie par le processus Rust.

La disposition appartient à `berth-core`, pas aux widgets :

- grille par écran, module de 142 × 150 px, gouttière 14 ;
- chaque widget posé a un écran, une colonne, une ligne, une largeur et une hauteur en modules, et un verrou ;
- un même widget se pose plusieurs fois (instances) ; chaque instance a trois tailles possibles : petite (1 case), large (2 de large), grande (2 × 2) ;
- pas de mode édition : on glisse une tuile à tout moment, avec accroche à la grille, d'un écran à l'autre, sans chevauchement ;
- un verrou général de la disposition bloque déplacements et retraits ;
- clic droit sur un widget : Taille, Ajouter un widget, Retirer ce widget, Verrouiller la disposition, Réglages, Quitter Berth ;
- un écran est désigné par un identifiant stable ; s'il disparaît, ses widgets passent sur l'écran principal et reviennent quand il revient ;
- une galerie liste le registre et pose un widget à la première place libre.

Toute la logique de placement est pure et testée dans `berth-core::layout` avant d'être branchée à une vue.

Rust ne tourne que côté Windows : `tools/win/berth-win` (`sync`, `cargo`, `pnpm`, `tauri`, `run`, `stop`) copie l'arbre sur Windows et y lance la commande. `tools/check.sh` est la barrière avant commit.

Technique d'affichage retenue par l'essai : une fenêtre ordinaire tenue en bas de la pile, jamais une fenêtre enfant du bureau (elle ne se dessine pas). Elle doit survivre à Win+D.

## Documentation du code

- Rust : `//!` en tête de chaque module (son rôle, ce qu'il ne fait pas) ; `///` sur chaque élément public ; sections `# Errors`, `# Panics` et `# Safety` quand elles s'appliquent. `#![warn(missing_docs)]` dans chaque crate.
- TypeScript : TSDoc sur chaque symbole exporté (ce qu'il fait, `@param`, `@returns`, `@throws`, `@example` pour les API de widgets). Vérifié par `eslint-plugin-tsdoc`.
- Un commentaire explique pourquoi, jamais ce que la ligne fait déjà. Une contrainte de Windows se commente avec sa source.
- Interdits : commentaire qui paraphrase le code, code commenté, bandeau décoratif, `TODO` sans ticket.
- Une décision d'architecture s'écrit dans `docs/adr/NNNN-titre.md` (contexte, décision, conséquences).
- Chaque crate et chaque paquet a un `README.md` court : rôle, interface publique, comment le tester.
- `cargo doc` et la génération TypeDoc passent sans avertissement.

## Qualité

- Tests d'abord pour toute logique pure (géométrie des écrans, disposition, réglages, migrations).
- `cargo clippy -- -D warnings`, `cargo fmt`, ESLint et `tsc --noEmit` passent avant tout commit.
- Une vue se vérifie sur un rendu réel avant d'être montrée ; une intégration Windows se vérifie sur la machine Windows avec le banc `tools/win-test` (voir plus bas), puis par le propriétaire.
- Consulter la documentation à jour de Tauri et du crate `windows` avant d'utiliser une API.

## Vérifier un comportement sur Windows

`tools/win-test/bt` pilote le Windows du propriétaire depuis WSL (copier `bt.ps1` dans `%TEMP%\berth-trial\test`). Commandes : `wins <processus>` (fenêtres, rectangles, cadre DWM, visible, au-dessus), `fg` (fenêtre au premier plan), `shot <nom> x y l h [largeur]` (capture, l'écran portrait commence à x = -2160), `key <codes hexa>` (ex. `5B 44` = Win+D), `drag x1 y1 x2 y2`, `click x y`, `rclick x y` (clic droit).

- Prévenir le propriétaire avant : la souris et le clavier bougent seuls.
- Un raccourci agit sur la fenêtre au premier plan, qui est souvent la sienne : la remettre dans son état d'origine après le test.
- Chaque comportement Windows d'un lot a son scénario de banc, et le compte rendu dit ce qui a été mesuré et ce qui ne l'a pas été.
- Arrêt de l'application d'essai : `taskkill`, puis l'exécutable avec `--restore` pour rendre la barre native.

Skills à utiliser : `superpowers:writing-plans` avant un lot, `superpowers:test-driven-development` pour la logique, `superpowers:systematic-debugging` sur un défaut, `code-review` puis `simplify` avant de proposer une fusion, `react-best-practices` pour les vues, `interfaces:better-accessibility` pour les contrôles, `andrej-karpathy-skills:karpathy-guidelines` pour rester simple.
