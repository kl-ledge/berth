# Essais : l’ouverture de Réglages et de « Quoi de neuf »

Fait le 2026-12-31 sur le PC du propriétaire, avec une version d’essai (debug) qui réunit cette correction et `feat/widget-sizes`. Écran principal à 125 %, thème sombre, transparence à 100 %. Une rafale de photos de la fenêtre part dès que Windows la dit visible.

## Ce que montrent les photos

| Cas | Avant `f68c47b0` | Avec `f68c47b0` |
| --- | --- | --- |
| Réglages demandé dès le démarrage, sur la page Widgets | Fenêtre et flou seuls pendant une centaine de millisecondes, puis le contenu | Complète dès sa première image, sur la page demandée |
| Réglages préparée d’avance, demandée 15 à 18 s après le démarrage | Complète dès sa première image | Pareil |
| « Quoi de neuf » au démarrage | Texte dès la première image, vidéo environ 50 ms après | Texte dès la première image, vidéo à l’image suivante |

L’échéance de 3 s n’a servi dans aucun de ces cas. La page demandée entre avec son animation habituelle.

## La mémoire, et la décision

Préparer Réglages 5 s après le démarrage coûtait environ 39 Mo de RAM en permanence dans cette version d’essai : 525,6 Mo contre 486,8 Mo en moyenne, mémoire privée de Berth et de ses processus WebView2, 60 s après le démarrage, trois démarrages de chaque. Le propriétaire a refusé ce coût. Réglages est donc créée à la première demande (`51311b07`).

Avec cette version, 12 s après le démarrage : la première ouverture montre la fenêtre complète dès sa première image, environ un tiers de seconde après la demande. « Quoi de neuf » a une barre de défilement aux couleurs du thème.

## Pas essayé

- Thème clair, transparence à 0, version finale (release).
- Réglages fermée sur une page, puis rouverte sur une autre par le menu d’un widget : l’ancienne page ne doit pas se voir.
- « Installer un widget » demandé dès la toute première ouverture.
- Une vue qui ne répond pas : la fenêtre après 3 s (testé dans le code seulement).
