# Recette : une page de réglages par widget (2026-12-31)

À faire dans Berth-dev, sur une copie des réglages. « À voir » dit ce qui doit se passer. Le résultat s'écrit dans la dernière colonne : oui, non, ou ce qui a été vu.

Il faut deux widgets installés : un ancien, écrit pour Berth 0.28 (sans `format`, tailles `small`, `wide`, `large`), et « Pause », dont le `widget.json` est dans `docs/external-widgets.md`, avec ce `view.js` :

```js
export function render(tile, { cols, rows, settings }) {
  tile.textContent = `${cols}×${rows} · ${settings.travail} min ${settings.message ? settings.texte : ""}`;
}
```

## La liste

| Geste | À voir | Résultat |
| --- | --- | --- |
| Ouvrir Réglages, Widgets | dans l'ordre : Taille, Verrouiller la disposition, « Widgets installés », « Livrés avec Berth » | |
| Lire les lignes | « 2 tuiles · dans la barre », « 1 tuile », « Pas affiché » : ce qui est vrai sur le bureau | |
| Défiler, ouvrir un widget au clavier (Tab, Entrée), puis « Widgets » | la liste revient au même endroit, le focus sur la même ligne | |

## La page

| Geste | À voir | Résultat |
| --- | --- | --- |
| Ouvrir l'ancien widget (format 1) | il marche comme avant : tuiles, taille et réglages gardés ; aperçu dans ses trois tailles | |
| Ouvrir « Pause », choisir 2×1 sous l'aperçu | l'aperçu dit « 2×1 » ; la tuile du bureau ne change pas | |
| Choisir la plus grande taille d'un widget qui va jusqu'à 4×4 | l'aperçu est réduit, entier et net, sans dépasser de son cadre ni du fond | |
| Cliquer dans l'aperçu d'un widget installé, puis de Musique | rien ne se passe ; le lecteur ne change pas | |
| Ouvrir Musique sans lecture et Mercedes sans compte | l'aperçu montre ce que montrerait la tuile, sans données d'exemple | |
| Ouvrir Horloge | « Ce widget n’a rien à régler. », pas de « Dans la barre du haut » ni « À propos de ce widget » | |
| « Dans la barre du haut » sur la page Avions | le widget entre dans la barre, en dernier, puis en sort | |
| « Ajouter une tuile », la fenêtre des réglages sur le deuxième écran | la tuile est posée sur ce deuxième écran ; la page reste ouverte | |
| La même chose sur un écran plein | « Pas de place libre sur cet écran. » ; rien n'est posé ailleurs | |
| La croix d'une tuile | la tuile part tout de suite ; le focus va sur « Ajouter une tuile » | |
| Verrouiller la disposition, puis revenir sur la page | croix grisées et sans effet, « La disposition est verrouillée. » ; « Ajouter une tuile » marche encore | |
| « Réglages de Pause… » au clic droit de sa tuile | sa page s'ouvre, la carte des réglages allumée un instant | |
| Chercher « pause », puis « adsb » dans les réglages | la page de Pause, puis celle d'Avions | |

## Les réglages déclarés

| Geste | À voir | Résultat |
| --- | --- | --- |
| Déplacer le curseur « Travail » à la souris, puis aux flèches | pas de 5, « min » après le nombre ; l'aperçu et la tuile suivent | |
| Lire « Travail » | « La durée entre deux pauses. » sous le nom | |
| Allumer puis éteindre « Afficher un message » | « Message » apparaît puis disparaît ; rallumé, son texte est toujours là | |
| Clic droit sur la tuile de Pause | « Afficher un message » y est et suit la page | |
| Lire sous les réglages | « Rien ne sort de ce PC. » | |
| Taper vite dans « Message », l'aperçu affiché | aucune lettre perdue, le curseur reste dans le champ | |
| Régler « Travail » sur 80, puis écrire `"max": 60` dans `widget.json` | le curseur et la vue montrent 50, la valeur par défaut | |
| Écrire `"format": 2` dans le même fichier | sur la ligne et sur la page : « widget.json : « note » demande « "format": 3 ». » | |

## Installer, désinstaller, réparer

| Geste | À voir | Résultat |
| --- | --- | --- |
| « Installer un widget… » avec un `.zip` | le widget est dans la liste ; sa ligne ouvre sa page | |
| « À propos de ce widget » | « Aucun accès », la version, l'auteur ; une version ou un auteur absent du fichier n'a pas de ligne | |
| « Désinstaller », puis « Annuler » ; recommencer et confirmer | rien d'abord ; puis la liste, « « Pause » est désinstallé. », le focus sur « Installer un widget… » ; ses tuiles disent « Widget indisponible » | |
| Casser `widget.json`, la page ouverte | la page montre l'erreur et « Désinstaller » seulement ; le fichier réparé, tout revient | |
| Mettre `while (true);` dans `render`, la page ouverte | en quelques secondes « Ce widget a rencontré une erreur. » ; la fenêtre des réglages répond toujours ; le fichier corrigé, l'aperçu et la tuile repartent, au besoin par « Recharger » | |
| Garder un widget sans tuile, ouvrir sa page, puis fermer, réduire et rouvrir la fenêtre | dans le Gestionnaire des tâches de Windows, le processus de l'aperçu disparaît à chaque fois ; l'aperçu revient à la réouverture | |

## L'affichage

| Geste | À voir | Résultat |
| --- | --- | --- |
| Tout refaire d'un coup d'œil en clair, puis en sombre, la page ouverte pendant le changement | l'aperçu suit le thème ; tout se lit | |
| Écran à 125 %, puis vertical à 150 % | l'aperçu est à sa place dans sa carte, bords et texte nets | |
| Fenêtre à sa plus petite taille | rien ne dépasse ; les tailles de l'aperçu passent à la ligne | |
| Animations réduites | aucun mouvement en changeant de page | |
