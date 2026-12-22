# Recette des applications de l'écran dans chaque dock

État : **à faire.** Aucun cas n'a encore été vérifié sur le Windows du propriétaire.

Spec : `docs/superpowers/specs/2026-12-22-dock-apps-per-screen-design.md` ; ADR 0020 ; maquette : `docs/mockups/berth-dock-screens.html`.

## Préparation

- Version testée : à noter. Date : à noter.
- Deux écrans au moins, trois pour l'exemple complet. L'écran 1 est le principal.
- Réglages › Dock : « Écrans » sur « Tous les écrans », « Applications ouvertes » sur « Celles de l’écran », « Masquer le dock » sur « Fenêtre agrandie », sauf mention contraire.
- Une application épinglée (Chrome) et deux non épinglées (VS Code, le terminal), une par écran : VS Code sur le 1, le terminal sur le 2, Chrome sur le 3. Avec deux écrans, mettre Chrome sur le 1.
- « (trois écrans) » marque un cas impossible à vérifier avec deux. Quand une variante à deux écrans existe, elle suit le cas.

## Ce que montre chaque dock

- [ ] Le dock de l'écran 1 montre les trois applications, chacune avec son point.
- [ ] Le dock de l'écran 2 montre Chrome sans point, puis le terminal avec son point.
- [ ] (trois écrans) Le dock de l'écran 3 montre Chrome seul, avec son point.
- [ ] Le trait de l'application au premier plan est sur le dock principal et sur celui de l'écran de sa fenêtre, pas sur les autres. À deux écrans : avec VS Code au premier plan, le trait est sur le dock principal seulement ; avec le terminal, sur les deux.

## Déplacer une fenêtre

- [ ] (trois écrans) Glisser le terminal de l'écran 2 à l'écran 3 : son icône change de dock pendant le glisser, dès que la fenêtre est en majorité sur l'autre écran. À deux écrans : le glisser de l'écran 2 à l'écran 1 ; son icône quitte le dock de l'écran 2 au même moment, et reste sur le dock principal.
- [ ] Glisser une fenêtre longtemps sur un même écran : le glisser reste fluide, les docks ne bougent pas.
- [ ] Envoyer la fenêtre sur l'autre écran au clavier (Win+flèches, Win+Maj+flèches) : son icône la suit.
- [ ] Glisser la fenêtre des réglages de Berth d'un écran à l'autre : son icône la suit aussi.

## Fenêtre réduite

- [ ] Réduire le terminal de l'écran 2 : son icône et son point restent sur le dock de l'écran 2. Microsoft documente que Windows garde l'écran d'avant la réduction ; aucun test automatique ne le vérifie.
- [ ] Cliquer sur cette icône dans le dock de l'écran 2 : la fenêtre revient sur l'écran 2.

## Clic, aperçus et menu

À deux écrans, lire « écran 1 » à la place de « écran 3 » dans cette section, sauf pour les cas marqués.

- [ ] Chrome ouvert seulement sur l'écran 3, clic sur Chrome dans le dock de l'écran 2 : sa fenêtre passe devant sur l'écran 3, aucune nouvelle fenêtre ne s'ouvre.
- [ ] Second clic au même endroit : la fenêtre n'est pas réduite.
- [ ] Clic droit sur Chrome dans le dock de l'écran 2 : le menu montre sa fenêtre, sans « Fermer ».
- [ ] Ouvrir une seconde fenêtre de Chrome sur l'écran 3, puis les aperçus de Chrome depuis le dock de l'écran 2 : la croix d'un aperçu, pour une épinglée ouverte seulement ailleurs, ferme cette fenêtre-là ; l'autre reste ouverte.

Avec Chrome sur deux écrans, deux fenêtres sur le 2 et une sur le 3 :

- [ ] Clic sur Chrome dans le dock de l'écran 2 : une fenêtre de l'écran 2 passe devant ; un second clic la réduit.
- [ ] Aperçus depuis le dock de l'écran 2 : ses deux fenêtres seulement. Depuis le dock principal : les trois.
- [ ] (trois écrans) Aperçus depuis le dock de l'écran 3, qui n'a qu'une fenêtre de Chrome : aucun ne s'ouvre.
- [ ] Le menu du dock de l'écran 2 montre ses deux fenêtres, celui du dock principal les trois.
- [ ] « Fermer » depuis le dock de l'écran 2 ferme ses deux fenêtres ; celle de l'écran 3 reste ouverte.
- [ ] « Fermer » depuis le dock principal ferme toutes les fenêtres de Chrome.

## Attention et invite UAC

- [ ] (trois écrans) « Masquer le dock » sur « Toujours ». Le terminal de l'écran 2 demande l'attention : les docks des écrans 1 et 2 reviennent avec la pastille, celui de l'écran 3 reste masqué. À deux écrans : VS Code, sur l'écran 1, demande l'attention ; le dock principal revient, celui de l'écran 2 reste masqué.
- [ ] Une invite UAC reste en attente : le bouclier est sur tous les docks, et tous reviennent.
- [ ] Cliquer sur le bouclier depuis un dock secondaire ouvre l'invite.

## Écrans et réglage

- [ ] Débrancher un écran secondaire : ses fenêtres apparaissent dans le dock de l'écran où Windows les a mises, et aucune fenêtre ouverte ne manque au dock principal.
- [ ] Débrancher l'écran 2 avec le menu de son dock ouvert : le menu se ferme, aucune fenêtre n'est fermée.
- [ ] Rebrancher l'écran : son dock revient, avec les fenêtres qui sont sur cet écran.
- [ ] Passer à « Toutes » : tous les docks montrent toutes les applications ouvertes, sans relancer Berth.
- [ ] Revenir à « Celles de l’écran » : chaque dock secondaire retrouve sa liste.
- [ ] « Écrans » sur « Écran principal » : la ligne « Applications ouvertes » disparaît. Revenir à « Tous les écrans » : « Celles de l’écran » est toujours choisi.

## Limite connue

Un programme qui déplace lui-même une de ses fenêtres en arrière-plan ne change l'icône de dock qu'à la lecture suivante : une autre fenêtre passe devant, s'ouvre ou se ferme. Ce n'est pas un échec de cette recette.
