# Faire un widget pour Berth

Un widget est un dossier qui contient deux fichiers texte : `widget.json`, qui le décrit, et `view.js`, qui le dessine. Aucun outil, aucune compilation, rien à changer dans Berth. Cette page suffit pour en écrire un, seul ou avec une IA à qui vous la donnez (« fais-moi un widget qui… »).

## Le dossier

```
%APPDATA%\Berth\widgets\<id>\
  widget.json     obligatoire
  view.js         obligatoire, un module JavaScript (ES)
  …               facultatifs : d’autres modules .js, des feuilles .css, des images, des polices
```

`%APPDATA%\Berth\widgets` se colle dans la barre d’adresse de l’Explorateur. Dans Berth : Réglages, page Widgets, « Ouvrir le dossier ».

Le nom du dossier est l’`id` du widget. Un dossier sans `widget.json` est ignoré, sans message. Berth ne surveille pas les fichiers dont le nom commence par un point (`.git`, fichiers temporaires d’un éditeur) : les modifier ne recharge rien.

## widget.json

```json
{
  "format": 2,
  "id": "mon-widget",
  "name": "Mon widget",
  "description": "Ce qu’il montre, en une ligne.",
  "version": "1.0.0",
  "author": "Votre nom",
  "icon": "M4 4h16v16H4z",
  "sizes": ["1x1", "2x1", "2x2"],
  "settings": []
}
```

| Champ | | Règle |
| --- | --- | --- |
| `id` | obligatoire | 2 à 32 caractères : minuscules sans accent, chiffres, tirets ; commence par une lettre. Le même que le nom du dossier. Ni un widget de Berth (`aircraft`, `calendar`, `clock`, `ledge`, `ledge-missions`, `lol`, `mercedes`, `music`, `network`, `system`, `weather`), ni un nom réservé de Windows (`con`, `nul`, `com1`…). Ne le changez plus ensuite : les tuiles posées et les réglages le retiennent. |
| `name` | obligatoire | Le nom affiché. |
| `description` | obligatoire | Une ligne, affichée dans la galerie et les réglages. |
| `sizes` | obligatoire | Les tailles permises, en cases : colonnes puis lignes, de 1 à 8 chacune. Une liste, sans répétition, ou un `min` et un `max` ; voir juste après. |
| `settings` | facultatif | La liste des réglages, voir plus bas. |
| `version`, `author` | facultatifs | Du texte. |
| `icon` | facultatif | Un tracé SVG dans un carré de 24 × 24, dessiné en trait de 1,8 aux bouts et angles ronds, sans remplissage (`h.01` dessine un point). Il commence par `M` majuscule et ne contient que les lettres de tracé `MmLlHhVvCcSsQqTtAaZz`, des chiffres, des espaces, `.`, `,` et `-`. Sinon Berth met une icône neutre. |
| `note` | facultatif | Une phrase sous les réglages, 300 caractères au plus. Par exemple, ce que devient ce qu’on y écrit. |
| `format` | facultatif | La version de ce format : `2` pour des tailles en cases, `3` pour une `note` ou pour un curseur, une aide ou une condition dans les réglages. `3` comprend `2`. Sans `format`, elle vaut `1`. |

Un champ inconnu est ignoré. Le fichier est en UTF-8, 64 Kio au plus, en JSON strict (ni commentaire, ni virgule en trop).

`sizes` s’écrit de deux façons :

```json
"sizes": ["1x1", "2x1", "2x2", "1x4"]
"sizes": { "min": "1x1", "max": "4x4" }
```

La liste donne les tailles exactes. `min` et `max` permettent toutes celles entre les deux, colonnes et lignes séparément : de `1x1` à `4x4`, `3x2` et `1x4` sont permises. Le `x` est la lettre, sans espace. Une tuile ajoutée prend la plus petite taille permise.

Ces deux écritures demandent `"format": 2` ou plus. Berth 0.28 ne lit que le format 1 : il refuse un widget au format 2 ou 3, avec « Ce widget demande une version plus récente de Berth. ». Les anciens noms `small`, `wide` et `large` valent `1x1`, `2x1` et `2x2`, et se lisent sans `format` : un widget qui les utilise marche sans changement.

## Les réglages

Berth les affiche dans ses réglages (page Widgets, puis la page du widget, « Réglages ») et garde leurs valeurs. Vous n’écrivez aucun formulaire. Une valeur vaut pour toutes les tuiles du widget.

```json
"settings": [
  { "id": "titre",  "label": "Titre",   "type": "text",   "default": "Vacances" },
  { "id": "seuil",  "label": "Seuil",   "type": "number", "default": 10, "min": 0, "max": 100 },
  { "id": "date",   "label": "Date",    "type": "date",   "default": "2027-02-13" },
  { "id": "points", "label": "Points",  "type": "toggle", "default": true, "menu": true },
  { "id": "unite",  "label": "Unité",   "type": "choice", "default": "j", "menu": true,
    "options": [{ "value": "j", "label": "Jours" }, { "value": "s", "label": "Semaines" }] }
]
```

| `type` | `default`, et valeur reçue par la vue | En plus |
| --- | --- | --- |
| `text` | texte, 500 caractères au plus (peut être vide) | |
| `number` | nombre | `min` et `max`, facultatifs ; `slider`, `step` et `unit`, voir plus bas |
| `date` | texte `AAAA-MM-JJ`, une date qui existe (jamais vide) | |
| `toggle` | `true` ou `false` | |
| `choice` | le `value` d’une des options | deux ou trois options s’affichent côte à côte, davantage en liste ; `options` : au moins une, chacune avec `value` et `label`, des textes non vides (`"5"`, pas `5`), `value` sans doublon |

Chaque réglage a un `id` (commence par une minuscule ; puis lettres sans accent, chiffres, `_`, `-` ; 32 caractères au plus ; unique), un `label`, un `type` et un `default` valable. `"menu": true`, permis pour `toggle` et `choice` seulement, ajoute le réglage au clic droit de la tuile.

Une seule entrée fausse et le widget est refusé.

### Curseur, aide, condition et note

Avec `"format": 3`, un réglage peut aussi avoir :

| Champ | Pour | Effet et règle |
| --- | --- | --- |
| `help` | tous les types | une ligne d’explication sous le nom du réglage, 200 caractères au plus |
| `when` | tous les types | le réglage ne s’affiche que si d’autres réglages ont les valeurs données |
| `unit` | `number` | l’unité, affichée à côté du nombre, 8 caractères au plus |
| `slider` | `number` | `true` affiche un curseur ; `min` et `max` deviennent obligatoires, `max` plus grand que `min` |
| `step` | `number` | le pas, plus grand que 0. Un curseur sans `step` avance de 1 |

Un `widget.json` qui les utilise tous :

```json
{
  "format": 3,
  "id": "pause",
  "name": "Pause",
  "description": "Le temps avant la prochaine pause.",
  "version": "1.0.0",
  "author": "Camille",
  "sizes": ["1x1", "2x1"],
  "settings": [
    { "id": "travail", "label": "Travail", "type": "number", "default": 50,
      "slider": true, "min": 10, "max": 90, "step": 5, "unit": "min",
      "help": "La durée entre deux pauses." },
    { "id": "message", "label": "Afficher un message", "type": "toggle", "default": false, "menu": true },
    { "id": "texte", "label": "Message", "type": "text", "default": "On respire",
      "when": { "message": true } }
  ],
  "note": "Rien ne sort de ce PC."
}
```

- **Curseur :** `max` et `default` doivent tomber sur un pas compté depuis `min`. De 10 à 90 par pas de 5, 50 convient, 52 non.
- **Condition :** `when` nomme un ou plusieurs réglages placés **avant** celui-ci dans la liste, chacun avec une valeur qu’il accepte. S’il y en a plusieurs, toutes doivent être vraies. Un réglage caché disparaît aussi du clic droit. Il garde sa valeur, et votre vue la reçoit toujours : c’est à elle de regarder si `message` est vrai.
- **Changer `min` ou `max` dans une nouvelle version :** une valeur gardée qui n’est plus permise est remplacée par `default`. Une valeur gardée entre deux pas reste telle quelle.

## La page du widget

Réglages, page Widgets : chaque widget a une ligne, qui ouvre sa page. On y trouve un aperçu, ses tuiles (en ajouter une, en retirer une), ses réglages, puis sa version, son auteur et « Désinstaller ».

L’aperçu est votre vraie vue, avec les réglages en cours, dans une taille permise. Elle est réduite si elle ne tient pas, mais `width` et `height` ne changent pas. Ni la souris ni le clavier ne l’atteignent. C’est une copie de plus, qui a ses propres variables et qui s’arrête quand on quitte la page ou que la fenêtre est cachée. Si elle se fige, les tuiles du même widget s’arrêtent avec elle ; « Recharger » les relance.

## view.js

```js
export function render(tile, { size, cols, rows, width, height, now, settings, data, send }) {
  tile.textContent = settings.titre;
}
```

Le module exporte `render`. Berth l’appelle à l’ouverture de la tuile, **à chaque minute**, et quand la taille, un réglage ou le thème change. `render` peut être `async`.

Chaque tuile charge sa propre copie de `view.js` : deux tuiles du même widget ne partagent aucune variable. Redimensionner une tuile, changer un réglage ou le thème rappelle seulement `render` ; déplacer une tuile ne l’appelle pas. La vue est **rechargée**, et ses variables perdues, quand un fichier du dossier change (ou que le widget est remplacé), au bouton « Recharger » et au redémarrage de Berth.

- `tile` : l’élément à remplir. Vide au premier appel, il **garde son contenu** ensuite : redessinez tout (`tile.innerHTML = …`) ou mettez à jour, mais n’ajoutez pas à chaque appel.
- `cols` et `rows` : la taille de la tuile en cases, colonnes et lignes.
- `width` et `height` : la place pour le contenu, en pixels à 100 %.
- `size` : `"small"`, `"wide"` ou `"large"`, le plus grand des trois anciens noms qui tient dans la tuile (`"small"` pour 1×4, `"large"` pour 3×5).
- `now` : un objet `Date`, l’heure actuelle. Servez-vous en pour l’heure et le jour, sans minuterie.
- `settings` : un objet avec une valeur par réglage, `{ titre: "Vacances", points: true }`.
- `data` : la dernière valeur donnée par le programme du widget ; un objet vide s’il n’a encore rien donné, ou sans programme.
- `send(nom, contenu)` : demande quelque chose au programme et renvoie une promesse, avec sa réponse ou une erreur dont `message` est la phrase à montrer. « Cette demande est trop grande. » sort au-delà de 64 Kio de contenu, mais aussi quand le nom est vide ou dépasse 64 caractères. Dans l’aperçu des réglages, `send` échoue toujours.

### Les tailles

Une case mesure 142 × 150 pixels et deux cases sont séparées de 14. La place pour le contenu est donc `width = cols × 156 − 44` et `height = rows × 164 − 44`.

| Tuile | `size` | Tuile (à 100 %) | `width` × `height` |
| --- | --- | --- | --- |
| 1×1 | `small` | 142 × 150 | 112 × 120 |
| 2×1 | `wide` | 298 × 150 | 268 × 120 |
| 2×2 | `large` | 298 × 314 | 268 × 284 |
| 1×4 | `small` | 142 × 642 | 112 × 612 |
| 4×2 | `large` | 610 × 314 | 580 × 284 |
| 4×4 | `large` | 610 × 642 | 580 × 612 |

Si vous permettez beaucoup de tailles, décidez d’après `width` et `height` plutôt que taille par taille : par exemple, montrer le détail à partir de 200 pixels de large.

La place est la tuile moins son bord de 1 px et la marge intérieure de 14 px de `tile` ; un élément en `height: 100%` la remplit. Pour aller jusqu’aux bords (une image de fond), placez un élément en `position: absolute; inset: 0`. Rien ne défile : ce qui dépasse est coupé. Coupez les textes longs :

```css
overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
```

L’utilisateur choisit la taille avec la poignée au coin de la tuile, avec la pastille sous la tuile ou au clic droit. La poignée donne toutes les tailles permises. La pastille et le clic droit en montrent six au plus : les plus petites de la liste ou, avec `min` et `max`, celles permises parmi 1×1, 2×1, 2×2, 1×4, 2×4 et 4×2 (s’il n’y en a aucune, `min` et `max`).

Si la grille de l’écran est plus petite que la tuile, Berth la montre à la plus grande taille permise qui tient, ou ne la montre pas s’il n’y en a aucune. La taille choisie revient avec la place. `cols`, `rows`, `width` et `height` disent toujours la taille montrée. De même, si une mise à jour de votre widget retire une taille, les tuiles qui l’avaient restent, à une taille permise.

L’utilisateur choisit aussi une échelle de 75 à 150 % ; vous dessinez en pixels, Berth met à l’échelle : `width` et `height` ne changent pas.

### L’apparence

Berth dessine la carte (fond, bord, coins). La page de la vue est transparente : **ne donnez pas de fond à `html`, `body` ou `tile`**, et n’écrivez pas `color-scheme`. La police est Geist (400, 500, 600), 13 px, ligne de 20 px, couleur `--at-ink`. Les `<style>` et les attributs `style="…"` sont permis.

Prenez **toutes les couleurs** dans ces variables CSS : elles suivent le thème clair ou sombre, l’accent choisi et la transparence des widgets. `prefers-color-scheme` ne dit rien du thème de Berth.

| Variable | Usage |
| --- | --- |
| `--at-ink`, `--at-ink2` | texte ; texte secondaire |
| `--at-coral`, `--at-coral-ink` | l’accent ; le texte posé sur l’accent |
| `--at-wash` | l’accent en voile, pour un survol ou une sélection |
| `--at-line`, `--at-line2`, `--at-line3` | traits, du plus discret au plus marqué |
| `--at-raise`, `--at-well` | un fond en relief (bouton) ; un fond en creux |
| `--at-card`, `--at-field`, `--at-pane`, `--at-side`, `--at-bench` | les autres fonds de Berth |
| `--info`, `--success`, `--warning` | une information ; un bon état ; un avertissement |
| `--at-warning-ink` | un grand texte gras posé sur un fond `--warning`, rien d’autre : en thème clair, un texte normal y serait difficile à lire |

Pour un avertissement en texte normal, écrivez en `--at-ink` et mettez `--warning` sur une icône ou un bord.

L’utilisateur règle la transparence des widgets de 0 à 100 %. Le fond de la carte s’estompe avec elle ; à 100 %, « Sans fond », la tuile est posée directement sur le fond d’écran. Le thème reste celui de Berth à toute valeur : « Sans fond » ne veut pas dire texte clair, il est noir en thème clair. Berth met lui-même un léger halo aux textes dès que le fond s’estompe et, à 100 %, une ombre aux SVG aussi. Donnez ces classes aux éléments concernés :

- `berth-inset`, un encart à fond plein : son fond devient `--at-raise` et s’estompe avec la carte ; à 100 %, il est remplacé par un contour ;
- `berth-track`, la piste d’une jauge : elle reçoit une ombre fine à 100 % ;
- `berth-filled`, un élément rempli de l’accent : il garde son fond, sans ombre sur le texte ;
- `berth-backdrop`, une image sous toute la tuile : elle s’estompe avec la carte ; à 100 %, elle est masquée.

Un widget déjà écrit avec ces classes n’a rien à changer.

Il n’y a aucun style tout fait : un `<button>` est celui du navigateur tant que vous ne le stylez pas.

```css
button { font: inherit; color: inherit; background: var(--at-raise); border: 0; border-radius: 8px; padding: 4px 10px; }
```

### Les clics

**Mettez vos clics sur des `<button>`** (un clic sur un élément à l’intérieur compte). Partout ailleurs, appuyer déplace la tuile : évitez un `div` cliquable, un lien, un `<input>` ou un `<select>`, et pour saisir quelque chose, déclarez un réglage. Le clic droit ouvre le menu de Berth, sur un bouton aussi. Un bouton `disabled` ne déplace pas la tuile, mais le clic droit n’y ouvre pas le menu.

Branchez l’action en JavaScript (`addEventListener` ou `.onclick = …`). Un attribut `onclick="…"` écrit dans le HTML est bloqué.

Ce qui change au clic se garde **hors de `render`**, qui est rappelé chaque minute :

```js
let count = 0;

export function render(tile) {
  tile.innerHTML = `<button type="button"></button>`;
  const button = tile.querySelector("button");
  button.textContent = count;
  button.addEventListener("click", () => (button.textContent = ++count));
}
```

Cet état est propre à chaque tuile et disparaît quand la vue est rechargée ou que Berth redémarre : **rien ne peut être enregistré** par la vue (`localStorage`, `sessionStorage`, `indexedDB` et les cookies lèvent une erreur).

### Les fichiers du dossier

- Un autre module : `import { x } from "./outils.js";`. Des données : mettez-les dans un module `.js` (un `.json` ne se lit pas).
- Une image, une feuille de style, une police : écrivez son chemin depuis votre dossier, dans le HTML comme dans un `<style>` ou un attribut `style` de la vue.
- Dans un fichier `.css`, un chemin part de ce fichier, comme partout : depuis `styles/vue.css`, écrivez `url("../images/fond.png")`.
- La balise `<base>` est refusée.

```js
tile.innerHTML = `
  <link rel="stylesheet" href="styles/vue.css">
  <img src="images/logo.png" alt="">`;
```

Si vous préférez React ou TypeScript, compilez vous-même vers un seul `view.js`.

## Ce qu’une vue ne peut pas faire

La vue est enfermée, pour qu’un widget ne puisse rien contre le PC ni contre Berth :

- **aucun accès au réseau** : ni `fetch` (même vers son propre dossier), ni `XMLHttpRequest`, ni `WebSocket`, ni image, police ou script venus d’Internet ; WebRTC est retiré ;
- ni `eval`, ni `new Function`, ni WebAssembly, ni script écrit dans le HTML ;
- ni fichier son ou vidéo (même en `data:`), ni nouvelle fenêtre, ni `alert`, ni envoi de formulaire ;
- aucune page, web ou de votre dossier, dans un `iframe` ;
- ni `navigator.clipboard`, ni position, ni notifications ;
- ni Web Worker, ni service worker ;
- rien à enregistrer, et aucune commande de Berth ou de Windows.

Sont là, entre autres : `Date`, `Intl`, `crypto.getRandomValues`, `crypto.randomUUID`, canvas, SVG… Web Audio (`AudioContext`) n’est pas bloqué, mais le son n’a pas été essayé dans Berth. De même, `document.execCommand("copy")` au clic d’un bouton a marché dans Chromium, pas encore essayé dans Berth.

Les minuteries, `requestAnimationFrame` et les animations CSS marchent. N’en lancez pas une nouvelle à chaque `render`. Berth ne les met pas en pause quand d’autres fenêtres couvrent la tuile, mais leur rythme n’y a pas été essayé : mesurez une durée avec `Date.now()`, pas en comptant les appels.

Lancer un programme, appeler une adresse web et garder une clé secrète ne sont pas encore possibles. Un `widget.json` qui contient `program`, `web` ou un réglage de type `secret` est refusé : « « program » demande une version plus récente de Berth. »

Autres limites : 10 Mio par fichier ; pas plus de 256 fichiers en cours de chargement à la fois (les suivants sont refusés). Une vue qui ne rend pas la main pendant 5 secondes (boucle sans fin) est arrêtée.

## Essayer

1. Créez le dossier `%APPDATA%\Berth\widgets\<id>\` avec les deux fichiers.
2. En quelques secondes, le widget est dans Réglages, page Widgets, « Widgets installés », et dans la galerie (clic droit sur une tuile, « Ajouter un widget… »). « Ajouter » le pose sur le bureau.
3. Modifiez et enregistrez : la tuile se recharge d’elle-même en moins de 3 secondes. Changez sa taille avec la poignée et essayez la plus petite, la plus grande, une étroite et une large, en clair et en sombre.

Berth n’a pas d’outils de développement. Pour lire une erreur de votre code, affichez-la dans la tuile le temps de la mise au point :

```js
export async function render(tile, context) {
  try {
    await draw(tile, context); // votre code
  } catch (error) {
    tile.textContent = String(error);
  }
}
```

Si la tuile montre quand même « Ce widget a rencontré une erreur. », `view.js` ne se charge pas (erreur de syntaxe, pas de `render` exporté, `import` d’un fichier absent) ou la vue s’est figée 5 secondes. Une erreur dans un clic ou une minuterie ne passe pas par ce `try` et n’affiche rien : l’action s’arrête là. Entourez-la de son propre `try`.

## Partager : un .zip

Compressez le dossier en ZIP (ni 7z, ni RAR) : clic droit sur le dossier dans l’Explorateur, puis la commande de compression en fichier ZIP ; ou, dans PowerShell :

```powershell
Compress-Archive -Path .\mon-widget -DestinationPath .\mon-widget-1.0.0.zip
```

`widget.json` doit être à la racine de l’archive ou dans son unique dossier. Au plus 100 Mio une fois décompressé, 2 000 fichiers et dossiers, 255 caractères par chemin, aucun lien.

Pour l’installer : Réglages, page Widgets, « Installer un widget… ». Si le widget est déjà là, Berth demande avant de le remplacer et garde ses réglages et ses tuiles. La même `version` du même nom n’est pas réinstallée : augmentez-la à chaque envoi.

« Désinstaller », en bas de la page du widget, supprime le dossier et oublie les réglages. Supprimer le dossier à la main garde les réglages : ils reviennent si le widget est remis.

## Les messages

**Sous le nom du widget, dans « Widgets installés », et sur sa page** (le widget n’est alors pas dans la galerie) :

| Message | À corriger |
| --- | --- |
| widget.json n’est pas lisible. | pas un objet JSON valide, ou plus de 64 Kio |
| widget.json : « x » est absent. | le champ `x` manque |
| widget.json : « x » n’est pas valide. | la valeur de `x` ne suit pas sa règle ; pour `settings`, ce n’est pas une liste ou deux réglages ont le même `id` |
| widget.json : réglage « r » : « x » n’est pas valide. | dans le réglage `r`, le champ `x` manque ou ne suit pas sa règle. Si c’est son `id`, `r` est sa place dans la liste, à partir de 1 |
| widget.json : « x » demande « "format": 3 ». | `note`, `help`, `when`, `slider`, `step` ou `unit` : écrivez `"format": 3` |
| widget.json : ces tailles demandent « "format": 2 ». | `sizes` est en cases : ajoutez `"format": 2` |
| widget.json : « id » doit être le nom du dossier. | renommez le dossier ou l’`id` |
| « x » est un widget de Berth. | choisissez un autre `id` |
| « x » demande une version plus récente de Berth. | `program`, `web`, `bar`, `optionsFrom`, ou un réglage de type `place`, `secret`, `account` ou `info` : retirez-le |
| Ce widget demande une version plus récente de Berth. | `format` supérieur à 3 |
| view.js est absent. | ajoutez `view.js` |
| view.js n’est pas lisible. | le fichier n’a pas pu être lu ; Berth réessaie |

**Sur la tuile, et le premier aussi à la place de l’aperçu :**

| Message | Pourquoi |
| --- | --- |
| Ce widget a rencontré une erreur. (« Recharger ») | `view.js` ne se charge pas, `render` a levé une erreur, la vue s’est figée ou n’a pas commencé à se charger en 30 secondes, ou le dossier a une des erreurs ci-dessus. Enregistrer un fichier recharge aussi. |
| Widget indisponible (« Retirer ») | le widget n’est plus dans le dossier (désinstallé, renommé) |

**À l’installation d’un .zip :** « … n’est pas une archive lisible », « … ne contient pas de widget.json », « widget.json doit être à la racine de … ou dans son unique dossier », « … contient un nom de fichier que Berth refuse » (nom interdit par Windows, ou chemin trop long), « … contient un lien », « … contient deux fois le même fichier » (deux noms qui ne diffèrent que par les majuscules), « … contient plus de 2 000 fichiers et dossiers », « … dépasse 100 Mio une fois décompressé », ou un des messages du premier tableau. 

**À l’installation ou à la désinstallation :**

| Message | Que faire |
| --- | --- |
| Un fichier de ce widget est utilisé par un autre programme. | fermez l’éditeur ou le programme qui le tient, puis recommencez |
| « … » n’a pas pu être copié dans le dossier des widgets. | vérifiez la place sur le disque |
| Windows a refusé de modifier le dossier du widget. | vérifiez vos droits sur le dossier |
| Un dossier « x » est déjà dans le dossier des widgets. | un dossier de ce nom n’est pas un widget : renommez-le ou supprimez-le |
| Ce fichier n’est plus disponible. Choisissez-le à nouveau. | relancez « Installer un widget… » |
| Berth lit encore vos widgets. Réessayez dans un instant. | attendez un moment |
| Ce widget n’est plus installé. | il a déjà été retiré |

## Un exemple complet : le compte à rebours

Les deux fichiers sont aussi dans [`examples/widgets/compte-a-rebours/`](../examples/widgets/compte-a-rebours).

`widget.json` :

```json
{
  "format": 2,
  "id": "compte-a-rebours",
  "name": "Compte à rebours",
  "description": "Les jours qui restent avant une date.",
  "version": "1.1.0",
  "author": "Camille",
  "icon": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  "sizes": { "min": "1x1", "max": "4x4" },
  "settings": [
    { "id": "titre", "label": "Titre", "type": "text", "default": "Vacances" },
    { "id": "date", "label": "Date", "type": "date", "default": "2027-02-13" }
  ]
}
```

`view.js` :

```js
// Berth calls render() when the tile opens, at every minute, and when its size, a setting or the
// theme changes. Drawing the whole tile again each time is the simplest way.

const STYLE = `<style>
  .cd { height: 100%; display: flex; flex-direction: column; justify-content: space-between; gap: 8px; }
  .title { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .days { font-size: 46px; font-weight: 600; line-height: 1; }
  .weeks { font-size: 18px; font-weight: 600; }
  .soft { color: var(--at-ink2); font-size: 12px; }
  .row { display: flex; justify-content: space-between; align-items: flex-end; }
  .row > :last-child { text-align: right; }
  .dots { display: grid; gap: 7px; }
  .dots i { aspect-ratio: 1; border-radius: 50%; background: var(--at-coral); }
</style>`;

export function render(tile, { width, height, now, settings }) {
  const [year, month, day] = settings.date.split("-").map(Number);
  const target = new Date(year, month - 1, day);
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // Rounded: a day of a clock change lasts 23 or 25 hours.
  const days = Math.max(0, Math.round((target - today) / 86_400_000));
  const date = target.toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" });

  const count = `<div><div class="days">${days}</div><div class="soft">${days > 1 ? "jours restants" : "jour restant"}</div></div>`;
  const detail = `<div><div class="weeks">${Math.floor(days / 7)} sem. ${days % 7} j</div><div class="soft">${date}</div></div>`;

  // One dot per day, in whole weeks across, and as many rows as the title and the count leave.
  const across = 7 * Math.max(1, Math.round(width / 134));
  const pitch = (width + 7) / across;
  const down = Math.floor((height - 102 + 7) / pitch);
  const dots = `<div class="dots" style="grid-template-columns: repeat(${across}, 1fr)">${"<i></i>".repeat(Math.min(days, across * down))}</div>`;

  tile.innerHTML = `${STYLE}<div class="cd">
    <div class="title"></div>
    ${height > 200 ? dots : ""}
    ${width > 200 ? `<div class="row">${count}${detail}</div>` : count}
  </div>`;
  // What a person typed goes in as text, never as HTML.
  tile.querySelector(".title").textContent = settings.titre;
}
```
