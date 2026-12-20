# Recette de l'attention dans le dock et de l'invite UAC en attente

Date : 2026-12-19, sur la machine du propriétaire. Branche `feat/dock-attention`.

Spec : `docs/superpowers/specs/2026-12-19-dock-attention-design.md` ; ADR 0019.

## Mesures faites pendant le développement

- **Invite en attente listée et ouverte** (sonde `probe --prompt`, tâche 1) : l'élévation de `cmd /c exit` demandée au nom d'une fenêtre qui n'est pas au premier plan laisse une fenêtre d'attente de `consent.exe`, listée par la sonde avec son titre « Interpréteur de commandes Windows demande votre autorisation ». Après un clic sur la boîte de la sonde : `activate` répond `true` mais l'invite reste en attente (il a fallu Alt+Tab) ; `SwitchToThisWindow` l'ouvre tout de suite. **Retenu : `SwitchToThisWindow`.**
- **Signal de clignotement** (sonde, tâche 3) : `FlashWindowEx` sur une fenêtre de test WinForms arrive comme `Attention` ; sur une boîte possédée par elle, l'événement désigne la fenêtre principale (après correction : `GW_OWNER` au lieu de `GA_ROOTOWNER`). Le premier clignotement juste après la perte du premier plan n'envoie rien, les suivants oui.

## Banc dans l'app

Date : 2026-12-20, de 12:20 à 13:20 environ, sur la machine du propriétaire, **en sa présence** : le banc lançait les fenêtres, changeait le premier plan (`bt focus`) et capturait ; le propriétaire faisait les clics dans le dock, répondait aux invites UAC et changeait les réglages.

### Build et machine

- Build : **Berth 0.20.0 installé** (release `v0.20.0`, commit `2cfac25`), mis à jour par l'updater. Pas de build debug : la fonctionnalité était déjà publiée.
- Réglages au départ : « Masquer le dock » sur « Fenêtre agrandie » (`dockHide = maximized`), un dock sur l'écran principal (`dockScreens = primary`), accent Corail, animations « Comme Windows », plein écran qui masque la barre.
- Windows 10.0.26300, un seul écran 1920 × 1080 à 100 %.

### Fenêtres du banc

Formulaires WinForms compilés pour le banc (`Add-Type -OutputType WindowsApplication`, hors git, dans `%TEMP%\berth-trial\test`), chacun sous son propre exe pour avoir son icône dans le dock :

- `benchfull.exe` : `bench-max` (agrandie, au premier plan des cas 5 à 9) et les fenêtres en plein écran sans bordure qui couvrent l'écran (`bench-full*`) ;
- `benchflash*.exe` : une fenêtre normale qui appelle `FlashWindowEx(FLASHW_ALL, 3 fois)` toutes les 2,5 s tant qu'elle n'est pas au premier plan, avec un nombre de clignotements fixé au besoin, puis arrête dès qu'elle est passée devant ; en mode « owned », c'est une boîte possédée qui clignote (`ShowInTaskbar` faux, ou vrai pour « ownedtb ») ;
- `benchelev.exe` : une fenêtre qui demande l'élévation de `cmd /c exit` avec `ShellExecute` « runas », sa propre fenêtre comme parent (`ErrorDialogParentHandle`), au bout d'un délai.

Captures : `bt shot`, hors git, dans `%TEMP%\berth-trial\test\` (préfixes `c1` à `c10`, `r1`, `r2`).

### Résultats

| # | Cas | Attendu | Résultat |
|---|---|---|---|
| 1 | Invite UAC en attente (élévation au nom d'une fenêtre en arrière-plan) | Une entrée bouclier avec le titre de l'invite, pastille qui bat | **Conforme** (`c1-c-invite`) : `bench-elev` derrière `bench-max` ; fenêtre d'attente de `consent.exe` réduite, titre « Interpréteur de commandes Windows demande votre autorisation » ; bouclier avec sa pastille au bout du dock. |
| 2 | Clic sur cette entrée | L'invite s'ouvre sur le bureau sécurisé ; après « Non », l'entrée disparaît | **Conforme**, vu par le propriétaire (pendant le cas 4) ; après « Non », `bench-elev2` lit « L'opération a été annulée par l'utilisateur », `consent.exe` n'existe plus et l'entrée a quitté le dock (`c2-sans-entree`, après le cas 3). |
| 3 | Clic droit sur l'entrée | Le nom et la fenêtre de l'invite seulement ; un clic sur la fenêtre ouvre l'invite | **Conforme**, vu par le propriétaire : infobulle avec le titre au survol, menu réduit au nom et à la fenêtre, l'invite s'ouvre au clic sur la fenêtre. |
| 4 | Invite en attente pendant une vidéo en plein écran | Le dock réapparaît par-dessus | **Conforme**, vu par le propriétaire : `bench-elev2` derrière `bench-full4` (plein écran) ; le dock est revenu par-dessus avec le bouclier. La capture du banc est tombée sur le passage au bureau sécurisé (blanche). |
| 5 | `FlashWindowEx` sur une fenêtre de test, fenêtre agrandie devant | Pastille sur l'icône, le dock réapparaît | **Conforme** (`c5-a-avant`, `c5-b-flash`) : dock caché derrière `bench-max`, puis revenu avec la pastille sur `bench-flash`. |
| 6 | La fenêtre qui clignote passe au premier plan | La pastille disparaît, le dock se cache de nouveau | **Conforme** (`c6-c-flashdevant`, `c6-d-maxdevant`) : clic du propriétaire sur l'icône ; `bench-flash` devant, plus de pastille ; `bench-max` remise devant, le dock se cache. |
| 7 | Clignotement pendant un plein écran | Le dock reste caché ; la pastille est là à la sortie du plein écran | **Conforme**, deux passages (`r1-*`, `r2-*`) : pendant le plein écran, dock caché ; à la fermeture de la fenêtre plein écran, le dock revient avec la pastille, sans nouveau clignotement. Voir « Écarts et remarques » : remettre une autre fenêtre devant n'est pas une sortie du plein écran. |
| 8 | Clignotement d'une boîte possédée | La pastille est sur l'application de la fenêtre principale | **Conforme pour une boîte qui a son bouton** : la sonde reçoit 24 `Attention` en 20 s, tous pour la fenêtre principale (`bench-ownedtb`), pas pour la boîte. **Limite de Windows pour une boîte sans bouton** (`ShowInTaskbar` faux) : aucun `HSHELL_FLASH` en 20 s, la sonde ne reçoit rien, pas de pastille. |
| 9 | Couleur d'accent changée (Réglages › Apparence) | La pastille prend la nouvelle couleur | **Conforme** (`c9b-*`) : accent Bleu, la pastille est bleue et sa taille varie sur six captures en 1 s (elle bat). |
| 10 | Animations réduites | La pastille reste fixe | **Conforme** (`c10-*`) : « Animations : Réduites », six captures en 1 s identiques au pixel près ; la pastille, bleue, fait aussi revenir le dock devant le terminal agrandi. |
| 11 | Dock sur tous les écrans | Chaque dock montre la pastille et réapparaît | **Non testé** : un seul écran sur cette machine. |

### Écarts et remarques

- **Boîte possédée sans bouton (cas 8).** Windows n'envoie pas `HSHELL_FLASH` quand `FlashWindowEx` vise une fenêtre qui n'a pas de bouton dans la barre des tâches. Berth ne peut pas la voir ; la barre des tâches native, qui écoute le même message, ne la verrait pas non plus. La remontée de la chaîne `GW_OWNER` est vérifiée sur une boîte possédée qui a son bouton.
- **Sortie du plein écran (cas 7).** Le dock compte un écran en plein écran tant que la fenêtre qui le couvre est là (`berth_core::bar::Fullscreen` : seule une observation de cette fenêtre lève l'état ; la barre suit la même règle). Passer `bench-max` devant la fenêtre plein écran, sans la fermer ni la réduire, a laissé le dock caché 5 s dans les deux passages, pastille comprise ; la fermeture l'a fait revenir. Un passage plus tôt (`c7-g`) a montré le dock revenu sans fermeture : non expliqué, la sonde tournait à ce moment-là.
- **Élévation demandée sans fenêtre.** Lancée par un PowerShell caché, l'élévation a ouvert l'invite tout de suite, sans fenêtre d'attente ; lancée dans une console, celle-ci s'est ouverte en onglet du Windows Terminal du propriétaire, revenu au premier plan, et l'invite s'est ouverte aussi. Le propriétaire a répondu « Oui » aux deux (`cmd /c exit`, sans effet). Seule une fenêtre parente en arrière-plan (`benchelev.exe`) laisse l'invite en attente.
- **Premier plan refusé.** Au cas 9, Windows a refusé un `SetForegroundWindow` du banc vers `bench-max` et a fait clignoter son bouton à la place : la pastille est venue sur `bench-max`, ce que l'on attend d'une application qui veut passer devant sans y avoir droit.
- **Entrées du propriétaire pendant le banc.** Une fois au cas 7 (écran noir, premier plan changé) : le banc s'est arrêté, a fermé ses fenêtres et a repris avec son accord. Une fois au cas 9 : un clic sur l'icône à pastille l'a fait partir avant la capture ; le cas a été rejoué.
- **Réglages.** Le propriétaire a changé l'accent (Bleu) et les animations (Réduites) pour les cas 9 et 10, puis les a remis (Corail, Comme Windows).
