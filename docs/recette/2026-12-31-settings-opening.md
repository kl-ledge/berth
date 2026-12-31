# Essais : l’ouverture de Réglages et de « Quoi de neuf »

Fait le 2026-12-31 sur le PC du propriétaire, avec une version d’essai (debug) qui réunit cette correction et `feat/widget-sizes`. Écran principal à 125 %, thème sombre, transparence à 100 %. Une rafale de photos de la fenêtre part dès que Windows la dit visible.

## Ce que montrent les photos

| Cas | Avant `f68c47b0` | Avec `f68c47b0` |
| --- | --- | --- |
| Réglages demandé dès le démarrage, sur la page Widgets | Fenêtre et flou seuls pendant une centaine de millisecondes, puis le contenu | Complète dès sa première image, sur la page demandée |
| Réglages demandé 15 à 18 s après le démarrage | Complète dès sa première image | Pareil |
| « Quoi de neuf » au démarrage | Texte dès la première image, vidéo environ 50 ms après | Texte dès la première image, vidéo à l’image suivante |

L’échéance de 3 s n’a servi dans aucun de ces cas. La page demandée entre avec son animation habituelle.

## La mémoire

Mémoire privée de Berth et de ses processus WebView2, 60 s après le démarrage, trois démarrages de chaque :

| | 1 | 2 | 3 | Moyenne |
| --- | --- | --- | --- | --- |
| Réglages préparée 5 s après le démarrage | 514,7 Mo | 537,0 Mo | 525,1 Mo | 525,6 Mo |
| Réglages créée à la demande | 493,1 Mo | 481,9 Mo | 485,3 Mo | 486,8 Mo |

La préparation coûte environ 39 Mo dans cette version d’essai. La décision revient au propriétaire.

## Pas essayé

- Thème clair, transparence à 0, version finale (release).
- Écran principal changé entre la préparation et la première ouverture.
- « Installer un widget » demandé dès la toute première ouverture.
- Une vue qui ne répond pas : la fenêtre après 3 s (testé dans le code seulement).
