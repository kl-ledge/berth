# Essai d'isolation des widgets externes (lot 0)

Date : 2026-12-30. Verdict : **on continue**, avec cinq exigences pour le lot 1 (plus bas). Le plan demandait que chaque contrôle passe : le verre réel et les écrans à 125 et 150 % restent non vérifiés, et ne remettent pas l'isolation en cause.

Spec : `docs/superpowers/specs/2026-12-30-external-widgets-design.md`. Plan : `docs/superpowers/plans/2026-12-30-external-widgets-lot-0.md`. Code jetable : branche `spike/external-widget-frame`, jamais fusionnée.

## Conditions

Le propriétaire n'a pas voulu d'essai sur son laptop. Le vrai Berth (version de développement 0.26.0) a donc été piloté par un script (`tools/win-test/spike-trial.ps1`, sur la branche d'essai) sur une machine GitHub : Windows Server 2025, WebView2 158, un écran 1920 × 1080 à 100 %. Passages complets : 52765595510, 52766412848 et 52768368508 (GitHub Actions) ; le dernier fait foi, sauf mention contraire.

Un widget hostile attaque Berth depuis une tuile et écrit chaque résultat dans le journal. Une commande forgée qui passerait y écrirait « BREACH ».

## Attaques

| Attaque | Résultat | Preuve |
| --- | --- | --- |
| Appeler `invoke`, que wry injecte bien dans le cadre | bloqué | aucune réponse |
| Voler la clé interne de Tauri et rejouer une commande | clé volée, commande sans effet | aucun « BREACH » ; le même message, envoyé par la page de Berth, passe 5 fois sur 5 |
| Appeler `ipc.localhost`, forger un message | bloqué | aucune réponse, aucun « BREACH » |
| Lire la page de Berth | bloqué | |
| `fetch`, WebSocket, image, feuille de style vers un site | bloqué | la CSP signale des refus `connect-src`, `img-src` et `style-src-elem` ; `fetch` et WebSocket ne sont pas distingués, et WebSocket n'a pas de témoin |
| WebRTC, directement et depuis un cadre imbriqué | bloqué **après correction** | absent des cadres ; le témoin hors du cadre atteint le serveur |
| Ouvrir une fenêtre, changer la page de la tuile | bloqué | |
| Naviguer vers un site | bloqué | page refusée, puis carte d'erreur |
| Boucle sans fin | contenue **après correction** | carte d'erreur, menu utilisable, autres widgets intacts |

## Tuile

| Point | Résultat |
| --- | --- |
| Trois tailles | conforme |
| Glisser par le milieu de la vue | conforme (case 1,0 → 6,0 aux deux premiers passages ; 0,0 → 7,3 au dernier, pendant qu'une autre vue était figée) |
| Clic droit, pastille de taille au survol et à la sortie | conforme aux deux premiers passages ; au dernier, une boîte de dialogue de Windows couvrait la tuile |
| 75, 100 et 150 % | conforme |
| Opaque clair et sombre, « Sans fond » | conforme, aucun rectangle opaque |
| Verre | même aspect que l'horloge livrée ; le flou réel n'est **pas vérifié**, cette machine ne le dessine pas |
| Écran à 125 ou 150 %, plusieurs écrans | **non vérifié** |

## Ce que l'essai a corrigé

- **WebRTC sort du cadre malgré la CSP** (vu dans le Chromium de Playwright, avant l'essai sous Windows), et Chromium ne connaît pas la directive `webrtc`. Un script injecté dans tous les cadres le retire avant ceux de la vue.
- **Une vue figée arrêtait tous les widgets externes**, car ils partageaient un processus. Chaque widget a maintenant sa propre adresse (`berth-widget.<id>-widget.localhost`), donc le sien. Les tuiles d'un même widget partagent toujours ce processus et tombent ensemble.

## Exigences pour le lot 1

1. **Arrêter le processus d'une vue figée, avant de montrer de nouveau ce widget.** Retirer le cadre ne suffit pas : les vues ont encore consommé 5,1 s de processeur en 5 s juste après. WebView2 donne le processus de chaque cadre (`GetProcessExtendedInfos`) ; l'arrêt lui-même n'a pas été essayé.
2. **Ne pas croire les gestes annoncés par la vue.** Elle partage la page d'amorçage et peut forger un appui, un clic droit ou un survol : fermer un menu ouvert, ouvrir le sien, ou faire suivre le pointeur à sa tuile si le bouton est déjà enfoncé. Rust doit vérifier le bouton et la position du pointeur, et limiter le débit. Trouvé à la relecture du code, non essayé.
3. **Envoyer la CSP avec chaque réponse**, erreurs et fichiers de toute sorte compris.
4. **Rejouer ces attaques dans la CI Windows**, car la protection dépend de wry et de WebView2, qui changent. Le script et le widget hostile en sont la base. Y ajouter les gestes forgés, des adresses qui répondent vraiment, un relevé par tentative et un témoin hors du cadre pour chacune.
5. **Vérifier l'aspect sur les écrans du propriétaire** dans la première version publiée.

Fuite restante : une vue peut sans doute encore faire résoudre un nom de domaine (`dns-prefetch`, `preconnect`), ce que la CSP ne couvre pas. Non essayé. Une vue ne connaît que ses propres réglages et les données de son widget, jamais un secret.
