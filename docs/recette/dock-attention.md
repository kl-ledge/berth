# Recette de l'attention dans le dock et de l'invite UAC en attente

Date : 2026-12-19, sur la machine du propriétaire. Branche `feat/dock-attention`.

Spec : `docs/superpowers/specs/2026-12-19-dock-attention-design.md` ; ADR 0019.

## Mesures faites pendant le développement

- **Invite en attente listée et ouverte** (sonde `probe --prompt`, tâche 1) : l'élévation de `cmd /c exit` demandée au nom d'une fenêtre qui n'est pas au premier plan laisse une fenêtre d'attente de `consent.exe`, listée par la sonde avec son titre « Interpréteur de commandes Windows demande votre autorisation ». Après un clic sur la boîte de la sonde : `activate` répond `true` mais l'invite reste en attente (il a fallu Alt+Tab) ; `SwitchToThisWindow` l'ouvre tout de suite. **Retenu : `SwitchToThisWindow`.**
- **Signal de clignotement** (sonde, tâche 3) : `FlashWindowEx` sur une fenêtre de test WinForms arrive comme `Attention` ; sur une boîte possédée par elle, l'événement désigne la fenêtre principale (après correction : `GW_OWNER` au lieu de `GA_ROOTOWNER`). Le premier clignotement juste après la perte du premier plan n'envoie rien, les suivants oui.

## Banc dans l'app

Build : _à remplir_ (debug de la branche). Résultat par cas : _à remplir_.

| # | Cas | Attendu | Résultat |
|---|---|---|---|
| 1 | Invite UAC en attente (élévation au nom d'une fenêtre en arrière-plan) | Une entrée bouclier avec le titre de l'invite, pastille qui bat | |
| 2 | Clic sur cette entrée | L'invite s'ouvre sur le bureau sécurisé ; après « Non », l'entrée disparaît | |
| 3 | Clic droit sur l'entrée | Le nom et la fenêtre de l'invite seulement ; un clic sur la fenêtre ouvre l'invite | |
| 4 | Invite en attente pendant une vidéo en plein écran | Le dock réapparaît par-dessus | |
| 5 | `FlashWindowEx` sur une fenêtre de test, fenêtre agrandie devant | Pastille sur l'icône, le dock réapparaît | |
| 6 | La fenêtre qui clignote passe au premier plan | La pastille disparaît, le dock se cache de nouveau | |
| 7 | Clignotement pendant un plein écran | Le dock reste caché ; la pastille est là à la sortie du plein écran | |
| 8 | Clignotement d'une boîte possédée | La pastille est sur l'application de la fenêtre principale | |
| 9 | Couleur d'accent changée (Réglages › Apparence) | La pastille prend la nouvelle couleur | |
| 10 | Animations réduites | La pastille reste fixe | |
| 11 | Dock sur tous les écrans | Chaque dock montre la pastille et réapparaît | |
