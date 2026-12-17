# Berth — la batterie dans le centre de contrôle

Date : 2026-12-17 · État : variante A livrée (#110), puis remplacée par la variante B le même jour : voir [`2026-12-17-status-hover-design.md`](2026-12-17-status-hover-design.md).

Maquette : [`docs/mockups/berth-battery-panel.html`](../../mockups/berth-battery-panel.html) (clair et sombre, interactive).

## Intention

La batterie se voit sur le bouton de la barre, mais le centre de contrôle qu'il ouvre n'en dit rien : ni pourcentage, ni état. Le propriétaire veut un petit module qui donne ces informations.

## Comportement

- Un module « Batterie » sous Luminosité, construit comme lui : le titre à gauche, l'état à droite (12 px, encre secondaire), le pourcentage en grand (28 px, 500), une jauge de 8 px remplie en corail jusqu'au niveau, puis un lien « Options d'alimentation ».
- La jauge n'est pas un curseur : elle ne se déplace pas et ne prend pas le focus. Elle porte `role="meter"`, nommée « Batterie », de 0 à 100.
- Le lien ouvre la page Windows « Alimentation et batterie » (`ms-settings:powersleep`) et ferme le panneau comme les liens du module Son (`"page"`).
- Texte de l'état :
  - branché, Windows dit qu'il charge : « En charge » ;
  - branché, ne charge pas, à 100 % : « Branchée, chargée » ;
  - branché, ne charge pas, sous 100 % (charge limitée par le PC) : « Branchée » ;
  - sur batterie, temps restant connu : « Sur batterie · environ 3 h 10 », ou « environ 45 min » sous une heure ;
  - sur batterie, temps inconnu (juste après avoir débranché) : « Sur batterie » ;
  - sur batterie sous 20 % : « Batterie faible », suivi du temps s'il est connu, en corail.
- Sans batterie (PC fixe, ou Windows ne connaît pas la charge) : pas de module, comme sur la barre.
- Le module suit l'instantané : il change sans rouvrir le panneau.

## Données

- `GetSystemPowerStatus` donne déjà le temps restant (`BatteryLifeTime`, en secondes, `0xFFFFFFFF` quand Windows ne le connaît pas, ce qui est toujours le cas chargeur branché). Il est lu dans le même appel que le pourcentage.
- Le temps est arrondi à 5 minutes côté Rust, pour que l'estimation de Windows, qui bouge souvent, ne fasse pas renvoyer l'instantané à chaque variation.
- `BatteryView` gagne deux champs : `filling` (le drapeau « en charge » de Windows ; `charging` garde son sens actuel, « branché », pour l'éclair de la barre) et `minutesLeft` (`null` quand il est inconnu).
- `SettingsPage` et `SystemPage` gagnent la page d'alimentation (`power`).

## Approches

- **A. Module « Batterie » (retenue)** : le plus lisible, l'état complet sur une ligne. Contrepartie : le panneau grandit d'environ 100 px.
- **B. Pied du panneau** : une ligne de 32 px à la façon de Windows 11. Plus discret, cible de clic petite.
- **C. Ligne compacte** : un module d'une ligne avec une grande icône. 56 px.

## Hors périmètre

Le mode économiseur de batterie (pas d'API publique pour le basculer), une notification de batterie faible, le temps avant la charge complète (Windows ne le donne pas dans cet appel), la santé de la batterie.

## Laissé au constructeur

Le nom exact des champs côté TypeScript, la place des tests, le découpage du composant.
