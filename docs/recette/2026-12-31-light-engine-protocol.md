# Protocole : un moteur plus léger pour Berth et ses widgets

Date : 2026-12-31. Écrit avant les mesures sous Windows, pour que les seuils ne suivent pas les résultats. Il sert deux fois : au prototype (branche `spike/light-engine`, jetable), puis à la vraie version.

## Ce qu'on veut décider

1. **Le petit moteur** : la vue d'un widget importé tourne dans QuickJS, dans un processus commun, et rend du HTML que Berth filtre et dessine. Remplace-t-il le cadre WebView2 ?
2. **Le partage** : les fenêtres de Berth utilisent un seul moteur de rendu, par la voie officielle (`NewWindowRequested`).

Chacun est jugé seul. L'un peut être retenu sans l'autre.

## Comment mesurer

- La même version de Berth pour tous les cas, une copie des réglages de l'utilisateur, les mêmes écrans. Le Berth installé est fermé, puis rouvert. La copie n'a pas de compte Mercedes.
- 50 s après le démarrage, mémoire privée de `berth.exe` et de tous ses descendants. Prototype : une fois par cas. Vraie version : trois fois, en alternant les cas ; on garde la médiane.
- Une image de chaque fenêtre de Berth, prise dans la fenêtre elle-même, jamais tout l'écran.

| Cas | Fenêtres | Widgets importés |
| --- | --- | --- |
| A | comme aujourd'hui | aucun |
| B | comme aujourd'hui | 3, en cadres |
| C | comme aujourd'hui | 3, petit moteur |
| D | partagées, option de Chromium (repère, non retenue : déconseillée par Microsoft) | aucun |
| E | partagées, voie officielle | aucun |
| F | partagées, voie officielle | 3, petit moteur |
| G | partagées, voie officielle | 10, petit moteur |

## Seuils

| | Retenu si | Prototype | Version finale |
| --- | --- | --- | --- |
| M1 | le petit moteur : son processus prend 10 Mo au plus pour 10 widgets | oui | oui |
| M2 | un widget importé de plus coûte 10 Mo au plus, sa tuile comprise (F → G, divisé par 7) | oui | oui |
| M3 | le partage : E fait gagner au moins 300 Mo sur A | oui | oui |
| M4 | le temps entre le lancement et la dernière tuile dessinée n'augmente pas de plus de 10 % | | oui |
| M5 | au repos pendant 5 minutes, pas plus de processeur qu'avant | | oui |
| M6 | après 2 h, la mémoire n'a pas monté de plus de 10 % | | oui |

## Ce qui doit marcher

| | Essai | Prototype | Version finale |
| --- | --- | --- | --- |
| V1 | Avions, dessiné par le petit moteur, ressemble à l'actuel en 1×1 et en 2×2 | oui | les cinq widgets, toutes tailles, clair et sombre, 0 / 60 / 100 % de transparence |
| V2 | toutes les fenêtres s'affichent en mode partagé : tuiles, barre, dock | oui | aussi menus, panneaux, recherche, Réglages, galerie, aperçu du dock, sur les deux écrans |
| V3 | un clic sur un bouton de widget arrive au programme ; appuyer ailleurs déplace la tuile | | oui |
| V4 | la barre du haut utilise le même moteur, sans fenêtre invisible | | oui |
| V5 | nombres et dates en français (QuickJS n'a pas `Intl` : Berth fournit ces fonctions) | | oui |

## Ce qui doit résister

| | Essai | Prototype | Version finale |
| --- | --- | --- | --- |
| S1 | un widget en boucle sans fin est arrêté, les autres tuiles continuent | oui | oui |
| S2 | un widget qui remplit la mémoire est arrêté à 32 Mo, les autres continuent | sous Linux | oui |
| S3 | HTML hostile (scripts, `onload`, images et styles venus d'Internet, `foreignObject`, liens, formulaires) : rien ne s'exécute, rien ne part sur le réseau | 14 cas, Chromium sous Linux | banc hostile sur GitHub, avec des centaines de cas de mutation |
| S4 | un widget ne lit ni ne couvre ce qui est hors de sa tuile (sélecteurs, `position: fixed`, animations) | | oui |
| S5 | aucune commande de Berth n'est appelable depuis un widget | | oui |
| S6 | le petit moteur tué : il est relancé, les tuiles reviennent seules | | oui |
| S7 | le moteur de rendu partagé tué : toutes les fenêtres reviennent seules en moins de 5 s | constaté, pas corrigé | oui |
| S8 | Berth tué : aucun processus ne reste, la barre de Windows revient | oui | oui |

## Décision

- M1, M2, V1, S1 tenus : on écrit la conception du petit moteur, format 6 des widgets, à valider avant de construire.
- M3, V2 tenus : on conçoit aussi le partage. S7 est alors une condition pour publier : une panne ne doit pas laisser un bureau vide.
- Un seuil manqué : on le dit avec le chiffre, et on ne retient pas cette partie telle quelle.

## Résultats du prototype

Le 2026-12-31, build de debug, un passage par cas, deux écrans, 8 tuiles. Le processeur du PC était déjà chargé (95 à 99 % dans la tuile Système) : les durées ne valent pas.

| Cas | Total | Moteurs de rendu | GPU | Petit moteur |
| --- | --- | --- | --- | --- |
| A aujourd'hui | 789 Mo | 14 = 498 Mo | 171 | |
| B + 3 cadres | 988 Mo | 20 = 674 Mo | 181 | |
| C + 3 légers | 924 Mo | 17 = 608 Mo | 186 | 2,8 |
| D option Chromium | 428 Mo | 1 = 148 Mo | 160 | |
| E partage | 456 Mo | 1 = 150 Mo | 181 | |
| F partage + 3 légers | 501 Mo | 1 = 182 Mo | 183 | 2,8 |
| G partage + 10 légers | 593 Mo | 1 = 245 Mo | 198 | 3,9 |

La version 0.29.0 installée, relancée depuis peu, prend 757 Mo : le cas A la représente bien. Elle prenait 1 270 Mo après des heures d'usage. La cause de cette montée n'est pas connue (M6 est à mesurer).

| | Résultat |
| --- | --- |
| M1 | tenu : 3,9 Mo pour 10 widgets et Avions |
| M2 | **manqué** : 13 Mo par tuile ((593 − 501) / 7), pour 10 visés. C'est la fenêtre de la tuile qui coûte, pas le widget (0,16 Mo) |
| M3 | tenu : 333 Mo gagnés (E contre A) ; 487 Mo avec 3 widgets importés (F contre B) |
| V1 | en partie : 1×1 pareil à l'actuel ; 2×2 dessiné. Aucun avion dans le ciel : la liste et le radar n'ont pas été vus |
| V2 | tenu pour les tuiles, la barre et le dock ; menus, panneaux, Réglages, galerie non essayés |
| S1 | tenu : boucle arrêtée à 200 ms, les autres tuiles dessinées |
| S2 | tenu sous Linux seulement |
| S3 | tenu : 14 cas sur 14, aucune requête (Chromium sous Linux) |
| S7 | **à construire** : le moteur partagé tué, toutes les fenêtres montrent « Impossible d'ouvrir cette page » et ne reviennent pas |
| S8 | tenu : aucun processus restant, barre de Windows rendue |

Le petit moteur sans le partage (C contre B) ne gagne que 21 Mo par widget. Les deux vont ensemble.

## Résultats du lot 0

Le 2026-12-31, même PC, prototype complété.

**La mémoire dans la durée**, 8 tuiles, sans widget importé :

| Après | 0.29.0 installée | Prototype | dont le moteur partagé |
| --- | --- | --- | --- |
| 1 min (0.29.0 : relancée depuis peu) | 757 Mo | 418 Mo | 131 |
| 5 min | | 562 Mo | 273 |
| 10 min | | 618 Mo | 329 |
| 17 min | 1 032 Mo | 633 Mo | 346 |
| 24 min | 1 045 Mo | 632 Mo | 343 |
| 30 min | non mesuré | 560 Mo | 271 |

Écart : 399 Mo à 17 min, 413 à 24 min. M7 est donc probable, mais pas prouvé : la 0.29.0 n'a pas été mesurée à 30 min, et le prototype est un build de debug. **La montée existe aussi en mode partagé**, d'environ 215 Mo, soit à peu près la somme des montées d'aujourd'hui ; elle redescend un peu à la fin. Le partage ne la supprime pas. Sa cause est à chercher dans le lot 1.

| Question | Réponse |
| --- | --- |
| Reprise après une panne | oui. Recharger les pages suffit : les fenêtres restent, un seul moteur, tout est redessiné 2 s après, deux fois de suite. Avec 3 widgets légers : 3 s |
| Menus et panneaux partagés | oui : recherche, centre de contrôle et menu d'une tuile dessinés. Leur transparence et leur fluidité n'ont pas été jugées |
| Droits par fenêtre | gardés : la barre s'est vu refuser une commande de la recherche |
| Petit moteur enfermé (AppContainer) | oui. Refusés : Internet, réseau local, lecture et liste du dossier de la personne, écriture, lancement d'un programme, 400 Mo de mémoire. Le même programme sans enfermement a tout atteint. Une vue se dessine en 1,3 ms |
| Ce que l'enfermement demande | un profil Windows à créer une fois (`CreateAppContainerProfile`) et à effacer à la désinstallation de Berth |
| Heure d'été dans QuickJS | **fausse** : juillet est donné en heure d'hiver. Les fonctions de date et la `Date` donnée aux vues doivent recevoir le décalage de Windows |

## Résultats du lot 1

Le 2026-12-31, même PC, vraie version, build de debug, deux écrans, 8 tuiles, sans widget importé. Un passage par cas, et non les trois prévus.

**La cause de la montée** : ce n'est pas une fuite. Après 8 minutes, un nettoyage forcé ramène le moteur de 265 à 107 Mo. Chaque source avait sa propre limite d'une publication par seconde, et chaque publication envoie tout l'état de Berth à toutes les fenêtres : 99 en 40 s, dont 31 où rien n'avait changé. Il n'y a plus qu'une limite pour toutes, et une valeur inchangée n'est plus publiée. Demander à WebView2 d'économiser la mémoire chaque minute a été essayé et rejeté : le moteur montait encore à 195 Mo en 3 minutes.

| Après | Partage seul | Avec moins de publications |
| --- | --- | --- |
| 1 min | 424 Mo | 407 Mo |
| 3 min | 511 Mo | 429 Mo |
| 5 min | 556 Mo | 444 Mo |

| | Résultat |
| --- | --- |
| M3 | tenu : 412 Mo à 60 s, contre 789 pour le cas A du prototype |
| M4 | à la limite : 2,7 s en partagé contre 2,4 à 2,5 s en séparé, trois passages alternés ; soit 0,2 à 0,3 s de plus, 8 à 12 % pour 10 visés |
| M5 | tenu sur 20 s, et non 5 minutes : 3,9 % d'un cœur en partagé, 5,4 % en séparé |
| M6 | **non mesuré** sur 2 h. À 5 minutes, la mémoire est à 9 % de plus qu'à 1 minute |
| V2 | tenu pour les tuiles, la barre, le dock, la recherche, le centre de contrôle, le menu d'une tuile, les Réglages, la galerie et « Quoi de neuf ». L'aperçu du dock n'a pas pu être ouvert sans piloter la souris |
| S7 | tenu : moteur tué, tout est redessiné en 0,6 à 0,8 s |
| S8 | tenu : Berth tué, aucun de ses 11 processus ne reste, la barre de Windows revient |

| Panne | Retour |
| --- | --- |
| Page figée | 10,8 s |
| Navigateur tué | 2,8 à 3,9 s, Berth redémarre |
| Trois pannes en deux minutes | 3,1 s, une fenêtre = un moteur (14, 736 Mo) |
| Page cachée absente | 11,6 s après le lancement, une fenêtre = un moteur |
| Moteur tué pendant l'ouverture des fenêtres | 1,2 à 3,1 s, selon le moment ; Berth redémarre si une fenêtre s'ouvrait |
| WebView2 refuse le partage | 12,2 s après le lancement, une fenêtre = un moteur |
| Navigateur qui s'arrête sans fin | Berth quitte et rend la barre de Windows |

**Les widgets importés ne partagent pas.** L'essai GitHub l'a montré, pas ceux du PC, où il n'y en avait aucun : dans une fenêtre partagée, leur vue ne se charge pas. Leurs tuiles et la page cachée de leur ligne dans la barre gardent donc leur moteur. Un widget importé coûte autant qu'en 0.29.0, jusqu'au petit moteur.
