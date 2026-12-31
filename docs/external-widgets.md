# Faire un widget pour Berth

Un widget est un dossier qui contient deux fichiers texte : `widget.json`, qui le décrit, et `view.js`, qui le dessine. S’il lui faut lire le PC ou Internet, il y ajoute [un programme](#un-programme). Aucun outil, aucune compilation, rien à changer dans Berth. Cette page suffit pour en écrire un, seul ou avec une IA à qui vous la donnez (« fais-moi un widget qui… »).

## Le dossier

```
%APPDATA%\Berth\widgets\<id>\
  widget.json     obligatoire
  view.js         obligatoire, un module JavaScript (ES)
  …               facultatifs : un programme, d’autres modules .js, des feuilles .css, des images, des polices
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
| `program` | facultatif | Le programme du widget, un fichier du dossier : voir [Un programme](#un-programme). |
| `bar` | facultatif | Une ligne dans la barre du haut : voir [Dans la barre du haut](#dans-la-barre-du-haut). |
| `note` | facultatif | Une phrase sous les réglages, 300 caractères au plus. Par exemple, ce que devient ce qu’on y écrit. |
| `format` | facultatif | La version de ce format : `2` pour des tailles en cases, `3` pour une `note` ou pour un curseur, une aide ou une condition dans les réglages, `4` pour un `program`, `5` pour `bar`. Chacune comprend les précédentes. Sans `format`, elle vaut `1`. |

Un champ inconnu est ignoré. Le fichier est en UTF-8, 64 Kio au plus, en JSON strict (ni commentaire, ni virgule en trop).

`sizes` s’écrit de deux façons :

```json
"sizes": ["1x1", "2x1", "2x2", "1x4"]
"sizes": { "min": "1x1", "max": "4x4" }
```

La liste donne les tailles exactes. `min` et `max` permettent toutes celles entre les deux, colonnes et lignes séparément : de `1x1` à `4x4`, `3x2` et `1x4` sont permises. Le `x` est la lettre, sans espace. Une tuile ajoutée prend la plus petite taille permise.

Ces deux écritures demandent `"format": 2` ou plus. Berth 0.28 ne lit que le format 1 : il refuse un widget au format 2 ou plus, avec « Ce widget demande une version plus récente de Berth. ». Les anciens noms `small`, `wide` et `large` valent `1x1`, `2x1` et `2x2`, et se lisent sans `format` : un widget qui les utilise marche sans changement.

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

### Un lieu, une liste ou une ligne du programme

Avec `"format": 4`, trois autres types, sans `"menu"` :

```json
{
  "format": 4,
  "id": "ma-voiture",
  "name": "Ma voiture",
  "description": "La batterie de la voiture, et la distance de la maison.",
  "version": "1.0.0",
  "author": "Camille",
  "sizes": ["1x1", "2x1"],
  "program": "voiture.ps1",
  "settings": [
    { "id": "maison", "label": "Maison", "type": "place", "default": "weather" },
    { "id": "voiture", "label": "Voiture", "type": "choice", "optionsFrom": "voitures" },
    { "id": "releve", "label": "Dernier relevé", "type": "info", "from": "releve" }
  ]
}
```

| Réglage | Ce que la personne voit | Valeur reçue par la vue et le programme |
| --- | --- | --- |
| `place` | « Aucun lieu », choisi au départ sans `default` ; « Comme la météo » ; ou « Un autre lieu » : une ville ou des coordonnées, pas une adresse | `{ "name": "Paris", "lat": 48.85, "lon": 2.35 }`, ou `null` sans lieu, même avec un `default` : prévoyez-le |
| `choice` avec `optionsFrom` | la liste de ce nom donnée par le [programme](#un-programme) ; « En attente du programme… » avant elle | le `value` choisi, ou `null` ; il reste gardé même s’il quitte la liste |
| `info` | la ligne de ce nom donnée par le programme, après « Le programme dit : » ; « Rien pour le moment. » avant elle | aucune |

`optionsFrom` et `from` demandent un `program`, et n’ont pas de `default`. Un widget a au plus 20 listes et 20 lignes. Un `place` demande l’[accord](#l’accord) de la personne, même sans programme : jusque-là, la vue reçoit `null`. « Comme la météo » suit la ville de la météo quand elle change.

## La page du widget

Réglages, page Widgets : chaque widget a une ligne, qui ouvre sa page. On y trouve un aperçu, ses tuiles (en ajouter une, en retirer une), ses réglages, puis sa version, son auteur et « Désinstaller ».

L’aperçu est votre vraie vue, avec les réglages en cours, dans une taille permise. Elle est réduite si elle ne tient pas, mais `width` et `height` ne changent pas. Ni la souris ni le clavier ne l’atteignent. N’y prenez pas le focus dès l’affichage (`focus()`) : un WebView2 récent le refuse, un ancien arrête l’aperçu, qui dit « Cet aperçu a voulu prendre le clavier. » C’est une copie de plus, qui a ses propres variables et qui s’arrête quand on quitte la page ou que la fenêtre est cachée. Si elle se fige, les tuiles du même widget s’arrêtent avec elle ; « Recharger » les relance.

## view.js

```js
export function render(tile, { size, cols, rows, width, height, now, settings, data, send }) {
  tile.textContent = settings.titre;
}
```

Le module exporte `render`. Berth l’appelle à l’ouverture de la tuile, **à chaque minute**, et quand la taille, un réglage, le thème ou les données de son [programme](#un-programme) changent. `render` peut être `async`.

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

Pour lire le PC, aller sur Internet ou enregistrer quelque chose, ajoutez [un programme](#un-programme) : lui n’est pas enfermé, et la personne doit l’accepter. Berth garde aussi [une clé ou un compte](#une-clé-ou-un-compte) pour ce programme. Il ne sait pas encore appeler lui-même une adresse web : un `widget.json` qui contient `web` est refusé, avec « « web » demande une version plus récente de Berth. ».

Autres limites : 10 Mio par fichier ; pas plus de 256 fichiers en cours de chargement à la fois (les suivants sont refusés). Une vue qui ne rend pas la main pendant 5 secondes (boucle sans fin) est arrêtée.

## Dans la barre du haut

Avec `"format": 5`, un widget peut aussi donner une ligne à la barre du haut, sans tuile posée. Annoncez-la dans `widget.json` :

```json
"bar": { "hint": "Les jours qui restent" }
```

`hint` dit en 40 caractères au plus ce que la ligne montre ; on le lit dans les réglages et l’éditeur de la barre. La personne ajoute ensuite le widget à la barre dans Réglages, page « Barre du haut ».

Dans `view.js`, exportez aussi `bar` :

```js
export function bar({ now, settings }) {
  return {
    parts: [{ icon: "M4 12h16M12 4v16" }, { text: "Vacances", shrink: true }, { text: "44 j", strong: true }],
    title: "Le samedi 13 février",
  };
}
```

`bar` rend des données, jamais du HTML : c’est Berth qui dessine. Elle peut être `async`. **`null` veut dire « rien à dire »** : le widget quitte la barre jusqu’à la prochaine ligne.

| Champ | Règle |
| --- | --- |
| `parts` | 1 à 8 éléments, de gauche à droite. Chacun a un seul de ces trois champs : `icon`, `text` ou `badge` |
| `icon` | un tracé comme l’`icon` de `widget.json`, 2 Kio au plus |
| `text`, `badge` | 1 à 200 caractères ; `badge` est un petit texte dans une pastille |
| `tone` | facultatif, sur chaque élément : `normal`, `soft`, `accent`, `success`, `warning` ou `error` |
| `strong` | facultatif, sur un `text` : `true` pour l’écrire en gras |
| `shrink` | facultatif, sur un `text` : `true` pour qu’il se coupe en premier |
| `title` | facultatif, 1 à 200 caractères : au survol, il suit les textes et les pastilles de la ligne |
| `menu` | facultatif, 12 entrées au plus : voir « Avec un programme », plus bas |
| `flash` | facultatif : `true` pour que la ligne clignote une fois si elle est nouvelle |
| le tout | 16 Kio de JSON au plus |

Un champ facultatif à `null` vaut un champ absent, un champ inconnu est ignoré. **Une seule valeur fausse refuse toute la ligne.** Un texte vide, ou avec un caractère invisible ou qui change le sens d’écriture, est refusé. Un texte collé dans un réglage peut en contenir, comme un trait d’union conditionnel : retirez-les de tout texte venu d’un réglage, et coupez-le à 200 caractères, comme le fait [le compte à rebours](#un-exemple-complet--le-compte-à-rebours).

**Quand elle est appelée.** Au départ, à chaque minute, et quand un réglage change ; pas quand l’apparence change. Jamais deux appels à la fois, et un par seconde au plus : après plusieurs changements rapprochés, seul le dernier état est donné. La réponse doit arriver en moins de 5 secondes, même si `bar` est `async` ; sinon la vue est arrêtée. N’y attendez rien du réseau : les données d’un widget viennent de [son programme](#un-programme).

**Avec un [programme](#un-programme).** `bar` reçoit aussi `data`, comme `render` : la dernière donnée du programme, un objet vide avant elle. Elle est rappelée à chaque nouvelle donnée. Le programme tourne tant que le widget est dans la barre, même sans tuile. S’il s’arrête après cinq échecs, la dernière donnée reste, le menu propose « Relancer », et les entrées de votre `menu` sont grisées jusque-là : ce n’est pas une erreur de votre ligne.

`bar` n’a pas `send` : c’est la personne qui demande, par le menu du widget dans la barre. Ajoutez-y des entrées avec `menu` :

```js
export function bar({ data }) {
  return {
    parts: [{ text: data.libre === undefined ? "Mesure en cours…" : `${data.libre} Go` }],
    menu: [{ label: "Mesurer maintenant", action: "mesurer", payload: { disque: "C" }, icon: "M4 12h16" }],
  };
}
```

| Champ d’une entrée | Règle |
| --- | --- |
| `label` | 1 à 200 caractères, ce que la personne lit |
| `action` | 1 à 64 caractères, le `name` que le programme reçoit |
| `payload` | facultatif, ce qui va avec ; `null` sans lui |
| `icon` | facultatif, un tracé, montré au bout de l’entrée |
| `disabled` | facultatif : `true` pour la griser |

Un clic ferme le menu et envoie l’action au programme, avec `"from":"bar"`. Sa réponse n’est montrée nulle part : envoyez une nouvelle `data`, et la ligne suivra. Le menu ouvert suit la ligne ; une action que la dernière ligne ne propose plus est refusée. **Ne mettez aucun secret dans `payload`** : il passe par les autres fenêtres de Berth. Sous l’aperçu, « Barre » donne `data` mais n’a pas de menu.

**Elle tourne à part.** Une copie de `view.js`, invisible, sert à la barre ; vos tuiles en ont d’autres. Une variable gardée par `render` n’existe donc pas dans `bar`, et `render` n’y est jamais appelée.

**La place.** Une ligne a 360 px de large au plus. Les textes `shrink` se coupent d’abord avec « … », puis les autres ; un texte qui n’a plus la place d’environ trois lettres disparaît en entier, et les icônes et les pastilles restent. Si elles ne tiennent toujours pas, elles disparaissent aussi, la dernière d’abord. Quand la barre est pleine, votre ligne peut descendre à 36 px, la place d’une icône : mettez l’essentiel en premier.

Pour essayer une ligne, choisissez « Barre » sous l’aperçu, dans la page du widget : si elle est refusée, le champ fautif est écrit dessous.

| Ce qui se passe | Ce que la barre montre |
| --- | --- |
| pas encore de ligne, ou l’[accord](#l’accord) manque | l’icône et le nom du widget, en gris |
| une ligne refusée, ou une erreur dans `bar` | la dernière bonne ligne ; sans aucune, l’icône et le nom |
| `view.js` n’exporte pas `bar`, ou ne se charge pas (une faute de syntaxe, par exemple) | l’icône et le nom, jusqu’à ce que vous changiez le widget |
| la vue est figée et a été arrêtée | l’icône et le nom, avec « Recharger » dans son menu |
| le dossier est en erreur, ou le widget désinstallé | rien ; sa place est gardée pour son retour |

**La mémoire.** Le premier widget importé dans la barre prend environ 50 Mo de mémoire, chacun des suivants environ 30 Mo. Un widget lourd peut prendre plus.

## Un programme

Une vue ne peut ni lire le PC, ni aller sur Internet, ni rien enregistrer. Un programme le peut : il fait le travail et donne ses résultats à la vue, qui les dessine.

```json
"format": 4,
"program": "mesure.ps1"
```

`program` est le chemin d’un fichier du dossier, avec `/` entre les noms : 120 caractères au plus, avec des lettres, des chiffres, des espaces simples et la ponctuation courante ; aucun nom ne commence par un point.

| Extension | Lancé par | À savoir |
| --- | --- | --- |
| `.ps1` | Windows PowerShell 5.1, présent sur tout Windows | le choix sûr pour partager, sauf sur un PC d’entreprise dont une règle interdit les scripts : Berth ne peut pas passer outre. Un script qui contient des accents s’enregistre en UTF-8 **avec** BOM ; sinon, restez en ASCII |
| `.exe` | Windows | rien à installer s’il contient tout |
| `.js`, `.mjs` | Node.js, qui doit être installé | préférez `.mjs` : selon la version de Node.js, un `.js` qui contient `import` peut être refusé. Berth ne lance pas `npm install` : réunissez tout dans un seul fichier, car un `node_modules` dépasse vite les 2 000 fichiers et dossiers d’un .zip |
| `.py` | Python, qui doit être installé | Berth ne lance pas `pip install` |

Le programme ne reçoit aucun argument et n’a pas de fenêtre. PowerShell et Python lisent et écrivent en UTF-8, sans rien régler.

### Ce qu’ils se disent

**Un objet JSON par ligne**, en UTF-8. Berth écrit sur l’entrée standard du programme, le programme répond sur sa sortie standard.

Berth écrit :

```
{"type":"start","settings":{"titre":"Vacances"},"secrets":{},"dataDir":"C:\\Users\\…\\widget-data\\mon-widget"}
{"type":"settings","settings":{"titre":"Rentrée"},"secrets":{}}
{"type":"action","id":7,"name":"mesurer","payload":{"disque":"C"},"from":"tile"}
```

- `start` : la première ligne, une seule fois. `dataDir` est le dossier où le programme peut garder des fichiers.
- `settings` : les réglages ou les secrets ont changé ; ils sont tous là.
- `secrets` : les [clés et les comptes](#une-clé-ou-un-compte) gardés, par l’`id` de leur réglage.
- `action` : la vue a appelé `send("mesurer", { disque: "C" })`. `payload` vaut `null` si elle n’a rien donné. `from` dit d’où elle vient : `tile` pour une tuile, `bar` pour une entrée du menu de la barre.

Le programme écrit :

```
{"type":"data","data":{"libre":42}}
{"type":"reply","id":7,"result":{"libre":41}}
{"type":"reply","id":8,"error":"Ce disque est absent."}
{"type":"options","values":{"voitures":[{"value":"a1","label":"Clio"}]}}
{"type":"info","values":{"releve":{"text":"il y a 2 min","tone":"soft"}}}
```

- `data` : ce que toutes les tuiles du widget montrent maintenant. La vue le reçoit dans `data`, et `render` est rappelé. Envoyez l’état entier à chaque fois : le nouveau remplace l’ancien.
- `reply` : la réponse à une `action`, avec le même `id`. `result` devient la valeur rendue par `send` ; `error`, une phrase en français, devient son erreur.
- `options` : les listes des réglages `optionsFrom`, par leur nom. Une liste vide veut dire qu’il n’y a rien à choisir. Une liste trop longue, ou avec deux fois le même `value`, est refusée et l’ancienne reste.
- `info` : les lignes des réglages `info`, par leur nom. `tone`, facultatif : `normal`, `soft`, `accent`, `success`, `warning` ou `error`. Un `text` vide retire la ligne. Listes et lignes s’oublient quand le programme s’arrête : renvoyez-les à chaque démarrage.

Dans la vue :

```js
export function render(tile, { data, send }) {
  tile.innerHTML = `<p></p><button type="button">Mesurer</button>`;
  const [text, button] = tile.children;
  // Au début, `data` est un objet vide.
  text.textContent = data.libre === undefined ? "Mesure en cours…" : `${data.libre} Go libres`;
  button.onclick = async () => {
    try {
      const { libre } = await send("mesurer", { disque: "C" });
      text.textContent = `${libre} Go libres`;
    } catch (error) {
      text.textContent = error.message;
    }
  };
}
```

### Une clé ou un compte

Avec `"format": 4` et un `program`, deux autres types de réglage, sans `"menu"` ni `"default"` :

```json
{
  "format": 4,
  "id": "ma-borne",
  "name": "Ma borne",
  "description": "La recharge en cours.",
  "sizes": ["1x1"],
  "program": "borne.ps1",
  "settings": [
    { "id": "prix", "label": "Clé pour les prix", "type": "secret", "optional": true, "help": "Demandez-la sur le site du service." },
    { "id": "compte", "label": "Compte de la borne", "type": "account", "fields": ["email", "password"] },
    { "id": "nom", "label": "Nom de la borne", "type": "text", "default": "", "when": { "compte": true } }
  ]
}
```

- `secret` : une clé que la personne colle dans un champ masqué. `optional` ajoute « · facultative » : à votre programme de marcher sans elle.
- `account` : un compte auquel votre programme se connecte. `fields` donne les champs, dans l’ordre : `email`, `username`, `password`, `code`, chacun une fois au plus. La personne doit tous les remplir.
- `when` peut attendre un compte connecté ou une clé gardée : `true`.

**Où va le secret.** Berth le garde dans le Gestionnaire d’identification de Windows, jamais dans ses réglages, et le donne à votre programme seul, dans `secrets` :

```
{"type":"start","settings":{…},"secrets":{"prix":"k-123","compte":"jeton-1"},"dataDir":"…"}
```

Une clé absente ou un compte non connecté n’est pas dans `secrets`. Votre vue ne reçoit jamais un secret : ne le mettez ni dans `data`, ni dans une réponse.

Si Windows refuse de rendre les secrets au démarrage, `start` arrive sans eux ; une ligne `settings` les apporte plus tard, dès que Windows accepte. Un programme sans secret attend donc, sans erreur.

**La connexion.** Au bouton « Se connecter », le programme reçoit ce que la personne a tapé, une seule fois :

```
{"type":"signIn","id":8,"setting":"compte","fields":{"email":"camille@exemple.fr","password":"…"}}
```

Il se connecte au service, puis répond avec le même `id`, en 60 secondes au plus :

```
{"type":"reply","id":8,"result":{"secret":"jeton-1","label":"camille@exemple.fr"}}
{"type":"reply","id":8,"error":"E-mail ou mot de passe refusé."}
```

- `secret` : ce que Berth garde et vous redonnera, 2 560 octets au plus. Donnez le jeton du service, pas le mot de passe : Berth oublie ce qui a été tapé.
- `label` : le nom du compte, montré dans la page, 100 caractères au plus.
- `error` : une phrase en français, montrée sous le formulaire. N’y répétez pas ce qui a été tapé.

La réponse ne compte que si la page du widget est encore ouverte. Une seule connexion à la fois.

Après une connexion, une ligne `settings` donne les secrets que Berth garde. Suivez toujours les derniers `secrets` reçus, pas votre propre réponse : si elle n’a pas compté, ce sont ceux d’avant.

**Le renouvellement.** Si le service donne un nouveau jeton, ou refuse l’ancien :

```
{"type":"secret","setting":"compte","value":"jeton-2"}
{"type":"secret","setting":"compte","value":null}
```

Avec `null`, le compte est déconnecté et la page redemande la connexion. Ces lignes ne valent que pour un compte connecté, pas pour une clé.

**Ce qui efface.** « Retirer » efface la clé. « Se déconnecter » efface le secret du compte, puis envoie `{"type":"signOut","setting":"compte"}` : oubliez ce que vous en gardez. « Retirer l’accord », « Désinstaller » et un dossier supprimé effacent tout.

**Le journal.** Berth y remplace par `•••` les secrets et ce qui a été tapé. Il ne reconnaît pas un secret que vous avez transformé (base64, adresse web, JSON), coupé sur plusieurs lignes, ou de moins de 4 caractères : n’écrivez jamais un secret.

### Sa vie

- **Un seul programme par widget**, quel que soit le nombre de tuiles.
- Il démarre avec la première tuile affichée, quand le widget entre dans la barre du haut, ou quand sa page est ouverte dans les réglages. Il s’arrête environ 10 secondes après la dernière de ces raisons.
- **Il doit rester en marche.** Un programme qui se termine de lui-même, même sans erreur, est relancé après 5 secondes, puis 30, puis 5 minutes. À la cinquième fois de suite, Berth affiche « Le programme de ce widget s’est arrêté. » et attend « Relancer ». Une minute de marche avec au moins une ligne comprise remet le compte à zéro. Pour mesurer toutes les heures, attendez dans le programme.
- **Pour l’arrêter, Berth ferme son entrée.** Il a alors 3 secondes pour finir (1 seconde quand Berth quitte) ; ensuite Berth l’arrête de force, avec tout ce qu’il a lancé. Quand la personne retire son accord, c’est de force et tout de suite : enregistrez au fur et à mesure, pas à la fin.
- Une session verrouillée ou un PC en veille n’arrête rien : le programme continue au réveil. Vérifiez l’heure plutôt que de compter les attentes, et attendez-vous à une connexion coupée.
- **Il tourne depuis une copie du dossier**, effacée ensuite. Lisez-y vos fichiers (`$PSScriptRoot`, `__file__`, `import.meta.url`), mais n’y écrivez rien : gardez vos fichiers dans `dataDir`. C’est aussi le dossier de travail : un chemin relatif écrit dans cette copie, et le fichier est perdu. Les raccourcis, les liens et les noms qui commencent par un point ne sont pas copiés.
- Enregistrer un fichier du dossier arrête le programme et le relance avec la nouvelle version.
- « Désinstaller » efface aussi `dataDir` et le journal.

### Les limites

| | |
| --- | --- |
| Une ligne `data` | 64 Kio ; au-delà, elle est jetée, « ligne non comprise » au journal, et la tuile garde l’ancienne |
| Le contenu d’un `send` | 64 Kio |
| Une ligne `reply` | 4 Mio |
| `data` transmis à la vue | un par seconde ; entre deux, Berth garde le dernier. Une `reply` n’attend pas : `send` peut finir avant que la tuile ait le nouveau `data`. Mettez dans `result` ce que le clic doit montrer aussitôt |
| Une liste `options` | 100 choix ; `value`, `label` et le texte d’une ligne `info` : 200 caractères |
| Demandes en attente | 32 à la fois, 10 secondes chacune |
| Lignes de Berth que le programme n’a pas encore lues | 64 ; au-delà, il est arrêté. Lisez toujours votre entrée |
| Le dossier | 100 Mio |

### L’accord

Rien du widget ne tourne, ni le programme ni la vue, avant que la personne ait accepté. La question vient après l’installation, au bouton « Autoriser… » de la tuile ou sur la page du widget. Elle nomme le fichier du programme et dit qu’il peut tout faire. L’accord se retire sur la même page, « Retirer l’accord ».

**L’accord porte sur le nom du programme et sur `version`, pas sur son contenu.** Un autre programme, une autre `version`, même plus ancienne, ou un `.zip` installé par-dessus redemandent. En attendant, rien ne tourne, mais les réglages, les clés et les comptes sont gardés. Si vous avez changé ces fichiers à la main, y remettre le programme et la version déjà acceptés, avant d’accepter les nouveaux, ne redemande rien ; après un `.zip`, si. Changez donc `version` à chaque fois que le programme change : Berth ne voit pas un script modifié sous la même version. « Retirer l’accord » efface les clés et les comptes, « Désinstaller » efface tout.

**Ce que l’accord ne protège pas :** le programme a les droits de la personne. Il peut lire et effacer ses fichiers, aller sur Internet, et demander à Windows de lancer autre chose plus tard, ce que Berth n’arrêtera pas. Berth n’a rien vérifié. N’acceptez que le widget de quelqu’un en qui vous avez confiance, et lisez le script avant si vous le pouvez. Si vous écrivez le widget, dites dans `description` ou `note` ce que le programme lit et à qui il parle.

Ne mettez jamais un mot de passe ou une clé dans le dossier, ni dans un réglage `text` : ils y sont écrits en clair. Demandez-les par un réglage [`secret` ou `account`](#une-clé-ou-un-compte).

### Le journal

Réglages, page du widget, « Journal du programme » (« Journal du widget » sans programme, s’il a une ligne dans la barre), « Ouvrir ». C’est le fichier `%LOCALAPPDATA%\Berth\widget-logs\<id>.log`. On y trouve ce que le programme écrit sur sa **sortie d’erreur**, et ce que Berth en a fait. Une erreur de la barre n’y est écrite qu’une fois, jusqu’à la prochaine bonne ligne :

| Ligne | Sens |
| --- | --- |
| démarré | |
| arrêté (code 0) | il s’est terminé sans erreur, de lui-même ou parce que Berth a fermé son entrée |
| arrêté (code 1) | une erreur dans le programme, **ou** Berth l’a arrêté de force : Windows donne le même code |
| ne lit plus ce que Berth écrit : arrêté | 64 lignes attendaient d’être lues |
| démarrage impossible : … | la raison donnée par Windows |
| ligne non comprise (42 octets) | une ligne mal formée ou trop longue |
| liste « voitures » refusée | trop longue, un `value` en double, ou un texte vide ou qui contient un caractère invisible |
| barre : « parts » n’est pas valide | la ligne donnée par `bar` est refusée, à cause du champ nommé ; la dernière bonne reste |
| barre : la fonction « bar » a échoué | `bar` a levé une erreur, ou ce qu’elle rend ne s’écrit pas en JSON |
| barre : « view.js » n’exporte pas « bar » | `widget.json` annonce `bar`, mais la vue n’a pas `export function bar` |
| barre : la ligne est trop grande | ce que `bar` rend dépasse 16 Kio de JSON |
| barre : l’action « mesurer » : … | une entrée du menu de la barre a échoué ; la suite est l’erreur du programme |

Pour vos essais, écrivez-y : `[Console]::Error.WriteLine("…")`, `print("…", file=sys.stderr)`, `console.error("…")`. N’y mettez rien de secret : Berth y remplace par `•••` les secrets qu’il connaît, mais [pas dans tous les cas](#une-clé-ou-un-compte). Ce que Berth et le programme se disent n’y est jamais. Il garde 256 Kio au plus, et 100 lignes par seconde.

### Essayer sans Berth

Un programme s’essaie dans un terminal, depuis son dossier. Il doit répondre une ligne JSON par demande, puis se terminer seul, puisque l’entrée se ferme :

```powershell
'{"type":"start","settings":{},"dataDir":"."}', '{"type":"action","id":1,"name":"double","payload":4,"from":"tile"}' | node horloge.mjs
```

Pour un `.ps1`, terminez la ligne par `| powershell -NoProfile -ExecutionPolicy Bypass -File .\disque.ps1`. Windows PowerShell 5.1 abîme les accents qu’il envoie ainsi ; Berth, non. Avec `"dataDir":"."`, le programme écrit dans le dossier du widget : pensez à y effacer ses fichiers.

### Modèles à copier

Les deux envoient `data` chaque minute et répondent à l’action `double` ; `horloge.mjs` se sert aussi d’un réglage. En PowerShell, partez de l’[exemple des disques](#un-exemple-avec-un-programme--les-disques).

`horloge.py` :

```python
import json, sys, threading, time

lock = threading.Lock()

def say(message):
    with lock:
        print(json.dumps(message), flush=True)

def measure():
    while True:
        say({"type": "data", "data": {"seconds": time.time()}})
        time.sleep(60)

threading.Thread(target=measure, daemon=True).start()

for line in sys.stdin:
    message = json.loads(line)
    if message["type"] == "action":
        if message["name"] == "double":
            say({"type": "reply", "id": message["id"], "result": message["payload"] * 2})
        else:
            say({"type": "reply", "id": message["id"], "error": "Action inconnue."})
# Berth a fermé l’entrée : le programme se termine ici.
```

`horloge.mjs` :

```js
import { createInterface } from "node:readline";

const say = (message) => process.stdout.write(`${JSON.stringify(message)}\n`);
let settings, dataDir;
const measure = () => say({ type: "data", data: { titre: settings.titre, seconds: Date.now() / 1000 } });

const lines = createInterface({ input: process.stdin });
lines.on("line", (line) => {
  const message = JSON.parse(line);
  const { type, id, name, payload } = message;
  // Rien avant `start` : il donne les réglages, et le dossier où lire et garder vos fichiers.
  if (type === "start") {
    dataDir = message.dataDir;
    setInterval(measure, 60_000);
  }
  if (type === "start" || type === "settings") {
    settings = message.settings;
    measure();
  }
  if (type !== "action") return;
  if (name === "double") say({ type: "reply", id, result: payload * 2 });
  else say({ type: "reply", id, error: "Action inconnue." });
});
// Berth a fermé l’entrée : le programme se termine.
lines.on("close", () => process.exit());
```

### Les erreurs courantes

| Ce qui se passe | Pourquoi |
| --- | --- |
| « ligne non comprise » dans le journal | un `print`, `Write-Host`, `Write-Output` ou `console.log` de mise au point : la sortie standard est réservée au JSON. Ou un JSON écrit sur plusieurs lignes (`ConvertTo-Json` sans `-Compress`) |
| la vue reçoit du texte à la place d’un objet | `ConvertTo-Json` s’arrête au deuxième niveau : ajoutez `-Depth 5` |
| la vue reste sans données | la sortie n’est pas envoyée tout de suite : un `.exe` doit vider sa sortie (`flush`) après chaque ligne |
| relancé sans fin, puis « s’est arrêté » | le script mesure une fois et se termine : il lui faut une boucle qui lit l’entrée |
| ne mesure qu’au clic | la lecture de l’entrée bloque la boucle : lisez-la dans un autre fil, ou avec `ReadLineAsync` comme l’exemple. En PowerShell, `[Console]::In` bloque même avec `ReadLineAsync` |
| « Le programme n’a pas répondu. » | un `reply` oublié, surtout en cas d’erreur ou d’action inconnue, ou un autre `id` |
| des accents abîmés en PowerShell | un `.ps1` sans BOM : gardez-le en ASCII |
| un texte venu du programme casse la tuile | mettez-le avec `textContent`, jamais dans `innerHTML` |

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
| widget.json : « x » demande « "format": 4 ». | `program`, `optionsFrom`, ou un réglage de type `place`, `info`, `secret` ou `account` : écrivez `"format": 4` |
| widget.json : « bar » demande « "format": 5 ». | écrivez `"format": 5` |
| widget.json : ces tailles demandent « "format": 2 ». | `sizes` est en cases : ajoutez `"format": 2` |
| widget.json : « id » doit être le nom du dossier. | renommez le dossier ou l’`id` |
| « x » est un widget de Berth. | choisissez un autre `id` |
| « x » demande une version plus récente de Berth. | `web` : retirez-le |
| Ce widget demande une version plus récente de Berth. | `format` supérieur à 5 |
| view.js est absent. | ajoutez `view.js` ; le même message avec le nom de votre programme : le fichier nommé par `program` n’est pas dans le dossier |
| view.js n’est pas lisible. | le fichier n’a pas pu être lu ; Berth réessaie |

**Sur la tuile, et le premier aussi à la place de l’aperçu :**

| Message | Pourquoi |
| --- | --- |
| Ce widget a rencontré une erreur. (« Recharger ») | `view.js` ne se charge pas, `render` a levé une erreur, la vue s’est figée ou n’a pas commencé à se charger en 30 secondes, ou le dossier a une des erreurs ci-dessus. Enregistrer un fichier recharge aussi. |
| Ce widget attend votre accord. (« Autoriser… ») | rien ne tourne avant l’accord, ni le programme ni la vue |
| Nouvelle version : 1.1.0. Autoriser à nouveau ? | de même : la version d’avant était autorisée, celle-ci attend |
| Ce widget a été remplacé. Autoriser à nouveau ? | de même, après un .zip de la même version |
| Le programme de ce widget s’est arrêté. (« Relancer ») | il s’est terminé ou n’a pas démarré cinq fois de suite ; la raison est souvent dans son journal |
| Node.js n’est pas installé sur ce PC. / Python n’est pas installé sur ce PC. (« Relancer ») | installez-le, puis « Relancer » |
| Le dossier de ce widget dépasse 100 Mio. (« Relancer ») | allégez-le |
| Berth est lancé en administrateur : ce programme ne démarre pas. (« Relancer ») | relancez Berth normalement : un programme aurait sinon tous les droits sur le PC |
| Widget indisponible (« Retirer ») | le widget n’est plus dans le dossier (désinstallé, renommé) |

**Les erreurs de `send`,** dans `error.message` :

| Message | Pourquoi |
| --- | --- |
| Le programme n’a pas répondu. | pas de réponse en 10 secondes, programme arrêté, ou déjà 32 demandes en attente |
| Cette demande est trop grande. | plus de 64 Kio, ou un nom vide ou de plus de 64 caractères |
| Ce widget envoie trop de demandes. | plus de 20 messages par seconde |
| Ce widget n’a pas de programme. | `program` manque dans `widget.json` |
| Un aperçu ne demande rien au programme. | normal dans les réglages : essayez sur une tuile |
| autre chose | le texte `error` de votre programme, 300 caractères au plus |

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
  "format": 5,
  "id": "compte-a-rebours",
  "name": "Compte à rebours",
  "description": "Les jours qui restent avant une date.",
  "version": "1.2.0",
  "author": "Camille",
  "icon": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  "sizes": { "min": "1x1", "max": "4x4" },
  "bar": { "hint": "Les jours qui restent" },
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

/** The day counted to, and the days until it: negative once it is past. */
function until({ now, settings }) {
  const [year, month, day] = settings.date.split("-").map(Number);
  const target = new Date(year, month - 1, day);
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // Rounded: a day of a clock change lasts 23 or 25 hours.
  const days = Math.round((target - today) / 86_400_000);
  return { days, date: target.toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" }) };
}

export function render(tile, { width, height, now, settings }) {
  const { days: left, date } = until({ now, settings });
  const days = Math.max(0, left);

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

/** What has no shape or turns the writing: Berth refuses a line that holds some, and a pasted title may. */
const UNSEEN = /(?!\u200D|\uFE0F)[\p{C}\p{Default_Ignorable_Code_Point}\u2800]/gu;

// For the top bar: Berth calls bar() at the start, at every minute and when a setting changes.
export function bar({ now, settings }) {
  const { days, date } = until({ now, settings });
  if (days < 0) return null;
  // A text of the line has 200 characters at most, and so may the title that a person typed.
  const title = [...settings.titre.replace(UNSEEN, "")].slice(0, 150).join("").trim();
  return {
    parts: [{ icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2" }, { text: `${days} j`, strong: true }],
    title: `${title} : ${date}`,
  };
}
```

## Un exemple avec un programme : les disques

Il montre la place libre, sur une tuile et dans la barre du haut, et mesure à nouveau au clic. Sa page a une liste et une ligne données par le programme. Les trois fichiers sont aussi dans [`examples/widgets/disque/`](../examples/widgets/disque).

`widget.json` :

```json
{
  "format": 5,
  "id": "disque",
  "name": "Disques",
  "description": "La place libre sur les disques de ce PC.",
  "version": "1.1.0",
  "author": "Camille",
  "icon": "M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0M4 6v12a8 3 0 0 0 16 0V6",
  "sizes": { "min": "1x1", "max": "2x4" },
  "program": "disque.ps1",
  "bar": { "hint": "La place libre" },
  "settings": [
    { "id": "disque", "label": "Disque à montrer", "type": "choice", "optionsFrom": "disks", "help": "Sans choix, tous les disques." },
    { "id": "mesure", "label": "Dernière mesure", "type": "info", "from": "measured" }
  ]
}
```

`disque.ps1` :

```powershell
# Berth starts this script once the person has allowed it, and ends it some seconds after its last
# tile left and it is out of the bar. It reads one JSON object per line on its input, and writes
# one per line on its output; what goes to the error output is in the widget's log.
#
# Keep this file in ASCII, or save it as UTF-8 with a mark: Windows PowerShell misreads the rest.

# [Console]::In would wait for a line without ever letting the script measure again.
$utf8 = New-Object Text.UTF8Encoding $false
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), $utf8

function Say($message) { [Console]::Out.WriteLine((ConvertTo-Json $message -Depth 5 -Compress)) }

# The latest data goes to every tile, as `data` in render(), and to the top bar, in bar().
function Send-Disks {
  $drives = [IO.DriveInfo]::GetDrives() | Where-Object { $_.DriveType -eq 'Fixed' -and $_.IsReady }
  $disks = @($drives | ForEach-Object { @{ name = $_.Name.TrimEnd('\'); free = $_.AvailableFreeSpace; total = $_.TotalSize } })
  Say @{ type = 'data'; data = @{ disks = $disks } }
  # For its page in the settings: the list 'disks' and the line 'measured'.
  $names = @($disks | ForEach-Object { @{ value = $_.name; label = $_.name } })
  Say @{ type = 'options'; values = @{ disks = $names } }
  Say @{ type = 'info'; values = @{ measured = @{ text = (Get-Date -Format 'HH:mm'); tone = 'soft' } } }
}

Send-Disks
$next = $reader.ReadLineAsync()
while ($true) {
  # Every minute, or as soon as Berth says something.
  if (-not $next.Wait(60000)) { Send-Disks; continue }
  $line = $next.Result
  # Berth closed the input: it is time to end.
  if ($null -eq $line) { break }
  $next = $reader.ReadLineAsync()
  $message = $line | ConvertFrom-Json
  # `start` and `settings` bring the settings, which only the view needs here.
  if ($message.type -ne 'action') { continue }
  if ($message.name -eq 'measure') {
    Send-Disks
    Say @{ type = 'reply'; id = $message.id; result = $true }
  } else {
    Say @{ type = 'reply'; id = $message.id; error = 'Action inconnue.' }
  }
}
```

`view.js` :

```js
// The program, disque.ps1, measures the disks; this only shows what it gave last.

const STYLE = `
  .dq { height: 100%; display: flex; flex-direction: column; gap: 10px; }
  .dq-disks { flex: 1; min-height: 0; overflow: hidden; display: flex; flex-direction: column; gap: 10px; }
  .dq-line { display: flex; justify-content: space-between; gap: 8px; white-space: nowrap; }
  .dq-line b { font-weight: 600; }
  .dq-line span, .dq-said { color: var(--at-ink2); font-size: 12px; }
  .dq-bar { height: 6px; margin-top: 5px; border-radius: 3px; background: color-mix(in srgb, currentColor 15%, transparent); }
  .dq-bar i { display: block; height: 100%; border-radius: 3px; background: var(--at-coral); }
  .dq-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .dq-said { overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-height: 15px; }
  /* One column: the message has its own lines, above the button and in place of the bars. */
  .dq-small .dq-foot { flex-direction: column-reverse; align-items: flex-start; gap: 5px; }
  .dq-small:has(.dq-foot .dq-said:not(:empty)) .dq-bar { display: none; }
  .dq-small:has(.dq-foot .dq-said:not(:empty)) .dq-disks { gap: 2px; }
  .dq button { font: inherit; font-size: 12px; color: inherit; padding: 3px 9px; border: 0; border-radius: 7px; background: color-mix(in srgb, currentColor 12%, transparent); }`;

const make = (tag, className, text = "") => {
  const element = document.createElement(tag);
  element.className = className;
  // What comes from the program goes in as text, never as HTML.
  element.textContent = text;
  return element;
};

const size = (bytes) => `${Math.round(bytes / 1024 ** 3).toLocaleString("fr-FR")} Go`;

// The disks to show; nothing until the program has spoken, as `data` is then an empty object.
const chosen = ({ data, settings }) => data.disks?.filter(({ name }) => settings.disque === null || name === settings.disque);

const disks = make("div", "dq-disks");
const said = make("span", "dq-said");
const button = make("button", "", "Actualiser");
let send;

// Says `text` for ten seconds; its tooltip has it whole.
let clearing;
function tell(text) {
  said.textContent = said.title = text;
  clearTimeout(clearing);
  if (text) clearing = setTimeout(() => tell(""), 10_000);
}

button.onclick = async () => {
  tell("");
  try {
    await send("measure");
    tell("À jour");
  } catch (error) {
    tell(error.message);
  }
};

function line({ name, free, total }, wide) {
  const top = make("div", "dq-line");
  top.append(make("b", "", name), make("span", "", wide ? `${size(free)} libres sur ${size(total)}` : size(free)));
  const bar = make("div", "dq-bar");
  const used = make("i", "");
  used.style.width = `${Math.round(100 * (1 - free / total))}%`;
  bar.append(used);
  const disk = make("div", "");
  disk.append(top, bar);
  return disk;
}

export function render(tile, { width, data, settings, ...berth }) {
  ({ send } = berth);
  if (!button.isConnected) {
    const foot = make("div", "dq-foot");
    foot.append(button, said);
    const all = make("div", "dq");
    all.append(disks, foot);
    tile.replaceChildren(make("style", "", STYLE), all);
  }
  tile.lastElementChild.classList.toggle("dq-small", width <= 200);
  const found = chosen({ data, settings });
  const lines = found?.map((disk) => line(disk, width > 200));
  if (lines?.length) disks.replaceChildren(...lines);
  else disks.replaceChildren(make("span", "dq-said", found ? "Ce disque est absent." : "Mesure en cours…"));
}

// The line of the top bar: three disks at most, and what the program can be asked for in its menu.
export function bar({ data, settings }) {
  const found = chosen({ data, settings });
  const shown = found?.slice(0, 3) ?? [];
  const texts = shown.map(({ name, free, total }) => ({ text: `${name} ${size(free)}`, tone: free < total / 10 ? "error" : "normal" }));
  const none = { text: found ? "Disque absent" : "Mesure en cours…", tone: "soft" };
  return {
    parts: [{ icon: "M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0M4 6v12a8 3 0 0 0 16 0V6", tone: "soft" }, ...(texts.length ? texts : [none])],
    title: shown.length ? shown.map(({ name, total }) => `${name} ${size(total)} en tout`).join(", ") : null,
    menu: [{ label: "Mesurer maintenant", action: "measure", icon: "M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6" }],
  };
}
```
