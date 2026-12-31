# Essais : la taille des tuiles

À faire par le propriétaire, sur son PC, avec la version préparée pour l’essai. Chaque ligne dit un geste et ce que vous devez voir. Notez « oui » ou « non » dans la dernière colonne, et ce que vous avez vu si c’est non.

État : **pas encore essayé**.

## Avant de commencer

- Regardez votre bureau, ou faites-en une capture : il doit être le même après la mise à jour.
- Installez le compte à rebours 1.1.0 (dossier `examples/widgets/compte-a-rebours`, en ZIP) : Réglages, page Widgets, « Installer un widget… ». Posez-en une tuile avec de la place libre à droite et en dessous.

## Après la mise à jour

| N° | Le geste | Ce que vous devez voir | Oui / non |
| --- | --- | --- | --- |
| 1 | Démarrez la nouvelle version. | Toutes vos tuiles sont là, à la même place et à la même taille. Vos réglages n’ont pas changé. | |

## La poignée

| N° | Le geste | Ce que vous devez voir | Oui / non |
| --- | --- | --- | --- |
| 2 | Laissez la souris un instant sur le compte à rebours. | La pastille des tailles apparaît, et un rond de couleur au coin en bas à droite. Ils ne se touchent pas. | |
| 3 | Allez de la tuile au rond, puis à la pastille. | Les deux restent affichés. Ils partent peu après que la souris a quitté le tout. | |
| 4 | Tirez le rond vers la droite et vers le bas, lentement. | Un cadre de couleur grandit case par case. La taille est écrite au milieu, par exemple « 2×3 ». | |
| 5 | Relâchez. | La tuile prend la taille du cadre. Son coin en haut à gauche n’a pas bougé, les autres tuiles non plus. | |
| 6 | Essayez 1×1, 2×1, 1×4, 4×2 et 4×4. | À chaque taille, le compte à rebours est lisible : rien de coupé, pas de barre de défilement. | |
| 7 | Tirez le rond au-dessus et à gauche de la tuile. | Le cadre s’arrête à 1×1. | |
| 8 | Avec deux écrans, tirez le rond jusque sur l’autre écran. | Le cadre s’arrête au bord de l’écran de la tuile. | |
| 9 | Cliquez sur le rond sans bouger la souris. | Rien ne change. | |
| 10 | Ouvrez le Gestionnaire des tâches en administrateur et laissez-le au premier plan. Tirez alors le rond d’une tuile, puis relâchez. | La taille change comme d’habitude. Si rien ne se passe, notez-le : Windows peut cacher l’état du bouton de la souris à Berth dans ce cas. | |

## Les refus

| N° | Le geste | Ce que vous devez voir | Oui / non |
| --- | --- | --- | --- |
| 11 | Tirez le rond par-dessus une autre tuile, puis relâchez. | Le cadre devient pointillé et dit « pas la place ». Au relâchement, aucune tuile ne change. | |
| 12 | Tirez le rond du compte à rebours jusqu’à 5 colonnes, là où il y a la place, puis relâchez. | Le cadre devient pointillé et dit « non prévue ». La tuile ne change pas. | |
| 13 | Sur l’horloge, tirez le rond jusqu’à 1×2. | « 1×2 · non prévue », en pointillé. | |
| 14 | Pendant que vous tirez, appuyez sur Échap. | Le cadre disparaît et la tuile garde sa taille, même quand vous relâchez ensuite. | |
| 15 | Pendant que vous tirez, appuyez sur Win+L, puis déverrouillez l’ordinateur. | La tuile a gardé sa taille. Il ne reste ni cadre, ni étiquette. | |
| 16 | Verrouillez la disposition (clic droit), puis passez la souris sur une tuile. | Ni pastille, ni rond. Déverrouillez ensuite. | |

## Ce qui ne doit pas avoir changé

| N° | Le geste | Ce que vous devez voir | Oui / non |
| --- | --- | --- | --- |
| 17 | Sur un widget qui a un bouton en bas à droite, cliquez ce bouton, près du coin. | Le bouton marche. Le rond ne prend que les clics faits sur lui. | |
| 18 | Changez la taille avec la pastille. | Un clic suffit. La taille actuelle est colorée. Une taille sans place est pâle et ne fait rien. | |
| 19 | Faites un clic droit sur le compte à rebours. | Six tailles sur une ligne, sans rien qui dépasse du menu. Un clic change la taille. | |
| 20 | Dans ce menu, utilisez les flèches ← et →, puis Entrée. | Le choix se déplace d’une taille à l’autre, et Entrée l’applique. | |
| 21 | Choisissez une grande taille à la pastille, là où une autre tuile gêne. | La tuile va à la place libre la plus proche. C’est la règle d’avant. | |

## Les échelles

| N° | Le geste | Ce que vous devez voir | Oui / non |
| --- | --- | --- | --- |
| 22 | Sur un écran réglé à 125 % dans Windows, refaites les essais 4 et 5. | Le cadre tombe exactement sur les cases. La tuile prend exactement sa place. | |
| 23 | Réglez la taille des widgets à 75 %, puis à 150 % (Réglages, page Widgets), et refaites les essais 2, 4 et 5. | Pareil. À 75 %, la pastille et le rond ne se touchent toujours pas. | |
| 24 | À 150 %, regardez une tuile 4×4 trop grande pour l’écran, puis revenez à 100 %. | Elle est montrée plus petite, ou pas du tout s’il n’y a pas de place, puis elle retrouve sa taille à 100 %. | |

Remettez à la fin votre taille de widgets et vos tuiles comme avant.
