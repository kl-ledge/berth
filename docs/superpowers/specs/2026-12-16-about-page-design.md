# Berth — page « À propos »

Date : 2026-12-16 · État : dessin B choisi par le propriétaire sur la maquette le 2026-12-16.

Maquette : [`docs/mockups/berth-about.html`](../../mockups/berth-about.html) (clair et sombre, interactive).

## Intention

La page ne montre que le logo, la version et la mise à jour. Le propriétaire la veut plus étoffée, pour quelqu'un qui découvre Berth : ce que c'est, où aller ensuite, et sur quoi ça repose.

## Comportement

De haut en bas :

1. Logo, « Berth », « Version x.y.z · licence MIT ».
2. La présentation : « Un bureau pour Windows 11 : une barre en haut, un dock en bas et des widgets, à la place de la barre des tâches. »
3. « Mises à jour » : inchangé.
4. Trois liens : « Code source » (GitHub), « Notes de version » (en anglais), « Signaler un problème » (GitHub, demande un compte).
5. « Crédits et mentions légales », replié quand on arrive sur la page, par la barre latérale ou par « À propos de Berth » (les réglages rouverts là où on les avait laissés gardent leur état). Déplié, il montre :
   - Open-Meteo, météo, CC BY 4.0 ;
   - adsb.lol, avions, ODbL ;
   - adsbdb, trajets des vols ;
   - la mention Riot Games du README, traduite : « Berth n'est pas approuvé par Riot Games et ne reflète pas l'avis de Riot Games ni des personnes qui produisent ou gèrent ses jeux. League of Legends et Riot Games sont des marques ou des marques déposées de Riot Games, Inc. »

Repliée, la page tient dans la fenêtre sans défiler. Un lien s'ouvre dans le navigateur par défaut ; si Windows refuse, c'est noté dans le journal, comme pour les pages de Réglages Windows.

| Lien | Adresse |
|---|---|
| Code source | `https://github.com/kl-ledge/berth` |
| Notes de version | `https://github.com/kl-ledge/berth/releases` |
| Signaler un problème | `https://github.com/kl-ledge/berth/issues/new/choose` |
| Open-Meteo | `https://open-meteo.com/en/licence` |
| adsb.lol | `https://www.adsb.lol/docs/open-data/api` |
| adsbdb | `https://www.adsbdb.com` |

## Contraintes

- La vue envoie le nom d'un lien, jamais une adresse : la liste des adresses est fixe, côté Rust. Seule la fenêtre des réglages a la permission.
- L'ouverture passe par le shell Windows, dans `berth-shell`, par `launch`, qui laisse le navigateur passer devant les réglages. Aucune nouvelle dépendance.
- L'élément repliable s'ouvre au clavier et annonce son état.

## Approches

- **A. Tout sur une page** : crédits visibles sans clic, mais la page dépasse d'environ 145 px et la mention Riot Games ne se voit qu'en défilant.
- **B. Crédits repliés (retenue)** : l'essentiel tient sans défiler. Contreparties : les crédits sont à un clic, et il y a un élément repliable à construire.
- **C. Un seul lien vers GitHub** : écartée, les crédits et la mention Riot Games resteraient hors de l'application.

## Hors périmètre

Les nouveautés affichées dans Berth, l'ouverture du dossier du journal, et la liste des licences des bibliothèques utilisées.
