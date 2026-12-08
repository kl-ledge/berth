# Recette — #12, « Bureau à distance » après un redémarrage d'Explorer

Plan du banc. Seul B0 a été mesuré ; B1 à B6 ne l'ont pas été, et aucun chiffre n'a été inventé.

Le correctif de la cause 3 (une seule relance pour une icône que son application a retirée ou cachée pendant le redémarrage) est dans l'arbre depuis la trace B0 : une icône listée, connue au redémarrage, que son application retire ou cache sans la renvoyer avant la fin du balayage reste listée ; à la fin du balayage, Berth poste `TaskbarCreated` à la seule fenêtre de son application (pas de diffusion), écrit `tray: asked for again a second time [...]`, puis, 5 s plus tard, retire celles toujours absentes (`tray: after asking a second time, not sent again, dropped [...]`). Pas de troisième demande, pas de balayage après. Les autres commits sont le déplacement des règles, la trace, la purge des fenêtres mortes, le propriétaire du handle, et la fenêtre de 3 s sur un ré-ajout précoce.

## Protocole

Prévenir le propriétaire : la souris et le clavier sont pilotés (`tools/win-test/bt`, `bt fg` avant toute touche, premier plan rendu à la fin).

Sauvegarder `settings.json`, `usage.json` et le presse-papiers. Arrêter le Berth installé (`taskkill /F /T`) puis `--restore`. Construire le worktree en release (`tools/win/berth-win tauri build` : même identifiant, donc mêmes réglages et les mêmes 5 épinglées) et lancer `berth.exe`. À la fin : arrêt, `--restore`, relance du Berth installé, réglages comparés.

Redémarrage d'Explorer : tuer le processus du shell, puis `explorer.exe`. Comptes : liste du tray ouverte, capture `tools/win-test/bt shot`. Journal : `crates/berth-shell/src/log.rs`.

## B0 — trace, avant le commit 3

Build avec la trace (`tray: restart call`), sans le commit de relance.

- T1 : 12 masquées + 5 épinglées, avec « Bureau à distance » ; `Get-Process msrdc` répond.
- Un redémarrage d'Explorer. Conserver le journal.
- Lire les lignes `tray: restart call` de « Bureau à distance » : séquence Add/Modify/Remove, `phase`, `callback`, `hidden`, `explorer_answer`.

Décision, une fois la trace lue :

- Remove sans Add vu ensuite, ou `hidden` jamais levé : livrer la relance unique telle que spécifiée.
- Add vu mais non listé : corriger cette règle, pas de relance.
- Rien après la 2e diffusion : relance, puis B1.

Résultat, mesuré le 2026-12-08 (main 5a28663, build release, même identité que le Berth installé) :

- T1 : 12 masquées, dont « Bureau à distance » (`msrdc.exe` de WSLg, `C:\Program Files\WSL\msrdc.exe`). Capture `captures/tray-restart-12/b0-t1-bar.png`.
- Après un redémarrage d'Explorer (`Stop-Process explorer`, relancé par Windows) : 11 masquées, sans « Bureau à distance ». Capture `b0-after-bar.png`, trace `b0-restart.log`.
- Séquence de « Bureau à distance » (`window=0x10802 uid=103`, rappel présent) : `Modify` en `Before` (+137 ms, Explorer répond 0), `Modify` en `AfterRestart` (+225 ms, Explorer répond 0), puis, après la demande de Berth, `Remove` en `AfterAsking` (+2935 ms, Explorer répond 0). Aucun `Add` ensuite. `hidden` n'est jamais renseigné.
- Les autres applications retirées (Claude, Razer, DPM, Ledge Desktop, NZXT CAM, Teams, Wallpaper Engine) envoient `Remove` puis `Add` dans les 50 ms qui suivent, et restent listées.

Décision : premier cas, « Remove sans Add vu ensuite ». La relance unique est livrée telle que spécifiée.

## B1 — T2 après correctif

Deux redémarrages d'Explorer d'affilée. Comptes à 5 s, 30 s, 2 min.

Attendu : 12 masquées + 5 épinglées à 30 s et à 2 min, avec « Bureau à distance » ; Sonar et Sécurité Windows jamais listés. Le 15 s de la recette précédente n'est plus exigé si la relance ajoute environ 5 s. Journal : une ligne `tray: after the restart` par balayage ; une ligne `asked for again a second time` au plus une fois par redémarrage ; aucun balayage après la relance.

Pendant la vérification finale, la trace continue avec `phase=AfterAskingAgain`.

Résultat : non mesuré.

## B2 — T4

Après B1, `msrdc.exe` tourne toujours et « Bureau à distance » est listé sans relancer Berth. Un clic gauche fait réagir l'application.

Résultat : non mesuré.

## B3 — fantôme

Lancer une icône de banc (processus qui pose une `NotifyIcon` « Banc 12 » et dort). Elle apparaît dans la liste. Tuer le processus : la ligne disparaît en moins de 90 s sans redémarrage d'Explorer ; journal `tray: dropped 1 icon(s) whose owner window is gone`. Une deuxième icône laissée en vie reste listée.

Résultat : non mesuré.

## B4 — handle recyclé

Non reproductible à la demande. Couvert par les tests purs de `reuses_entry`. Au banc, non-régression seulement : pendant B1 et 2 min d'usage normal, aucune ligne `is now owned by another process` et aucune icône perdue.

Résultat : non mesuré.

## B5 — ré-ajout précoce

Après trois redémarrages d'Explorer, Sonar et Sécurité Windows restent absents (12, pas 13 ni 14). Le journal les nomme toujours dans `held out, re-added with a callback after a restart`.

Résultat : non mesuré.

## B6 — pas de boucle

Berth reste silencieux 2 min après le redémarrage (pas de rafale hors des quelques secondes habituelles). L'ordre des 5 épinglées est inchangé. « Quitter l'application » rend les icônes à Explorer.

Résultat : non mesuré.

## Passe finale

`tools/check.sh` via `berth-win` (fmt, clippy `-D warnings`, `cargo test --workspace`, tsc, eslint, vitest, `node --test`). Non exécutée sur cette branche.
