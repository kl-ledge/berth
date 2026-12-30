# Berth — widgets externes

Date : 2026-12-30 · État : validé par le propriétaire le 2026-12-30. Lot 0 (essai d'isolation) fait, concluant.

« Propriétaire » marque ce qu'il a décidé dans la conversation du 2026-12-30. « Proposé » marque les choix du rédacteur, à corriger à la relecture. Une fois validé, ce document remplace la ligne « widgets installés sans recompiler Berth » du hors périmètre de la spec de base et la phrase « Widgets ship with Berth's source » de l'ADR 0010 ; un nouvel ADR l'enregistre.

## Intention (propriétaire)

N'importe qui peut se faire son widget sans que Berth le développe ni l'intègre pour tout le monde. Cela doit rester simple et facile.

Le cas de départ : Joffrey a fait le widget League of Legends et en prépare deux autres pour des jeux. Le propriétaire ne s'en sert pas et ne veut pas alourdir Berth avec ce qui ne sert qu'à une personne. Aujourd'hui, League of Legends représente environ 6 000 lignes, réparties entre `packages/widgets/src/lol`, `berth-core`, l'application et les réglages.

## Buts

- Un widget est un dossier. Sans données propres, il tient en deux fichiers texte et ne demande aucun outil ni aucune compilation.
- Un widget de jeu peut lire un logiciel du PC sans aucune modification de Berth.
- Un widget externe se place, se déplace, se redimensionne et se règle comme un widget livré avec Berth.

Réussi si Joffrey publie ses deux prochains widgets sans PR dans Berth, et si le compte à rebours donné en exemple s'écrit avec la seule page de documentation.

## Hors périmètre

- Boutique, catalogue, installation depuis une adresse, mise à jour automatique des widgets.
- Tailles autres que petite, large et grande (propriétaire : les trois suffisent).
- Vue d'un widget externe dans la barre du haut. League of Legends n'en a pas.
- Réglages propres à chaque tuile : comme aujourd'hui, un réglage vaut pour toutes les tuiles du widget.
- Sortir de Berth un widget déjà livré. League of Legends y reste pour le moment (propriétaire) ; le format doit seulement ne pas empêcher de le sortir un jour.

## À éviter absolument

- Qu'un widget externe fasse tomber Berth, bloque une autre tuile ou laisse un programme tourner après Berth.
- Qu'un widget lance un programme ou aille sur Internet sans accord de l'utilisateur.
- Qu'une vue externe puisse appeler les commandes de Berth.
- Qu'un nouveau besoin d'un widget oblige à modifier Berth.

## Approches considérées

- **A. Un dossier avec une vue et un programme facultatif. Retenue par le propriétaire.** Aucun jeu ne demande de toucher à Berth. En contrepartie, le programme a les droits de l'utilisateur, d'où l'accord demandé.
- **B. Une vue seule, avec des accès fournis par Berth** (lire tel fichier, appeler telle adresse). Plus sûre, mais chaque besoin imprévu ramène le travail dans Berth. On en garde un seul accès, l'appel d'une adresse web, pour éviter un programme dans les cas simples.
- **C. Du code Rust chargé dans Berth.** Écartée : un widget qui plante emporterait le bureau.

## Le dossier d'un widget

`%APPDATA%\Berth\widgets\<id>\` (`Berth-dev` pour une version de développement).

```
widget.json    obligatoire
view.js        obligatoire, un module ES
mon-jeu.exe    facultatif, le programme
images…        facultatives, lues par la vue avec un chemin relatif
```

### widget.json

```json
{
  "id": "mon-jeu",
  "name": "Mon jeu",
  "description": "Le rang et les dernières parties du jeu.",
  "version": "1.0.0",
  "author": "Joffrey",
  "sizes": ["small", "wide", "large"],
  "settings": [
    { "id": "queue", "label": "File classée", "type": "choice", "default": "solo", "menu": true,
      "options": [{ "value": "solo", "label": "Solo" }, { "value": "flex", "label": "Flex" }] }
  ],
  "program": "mon-jeu.exe"
}
```

- `id`, `name`, `description` et `sizes` sont obligatoires. `id` suit la règle existante (`^[a-z][a-z0-9-]{1,31}$`) et doit être le nom du dossier. L'identifiant d'un widget livré avec Berth est refusé.
- `icon` : un tracé SVG 24 × 24, comme `glyph` aujourd'hui. Absent : une icône neutre.
- `settings[].type` : `text`, `number`, `date`, `toggle`, `choice` ou `secret`. Un `secret` (une clé d'API) est masqué à la saisie, gardé dans le Gestionnaire d'identification de Windows et transmis au programme et aux appels web seulement ; la vue et le snapshot savent s'il est rempli, jamais sa valeur. `menu: true`, permis pour `toggle` et `choice`, ajoute aussi le réglage au clic droit de la tuile.
- `sizes` n'a pas à contenir `small` : la galerie pose alors la plus petite taille déclarée, et non toujours une case comme aujourd'hui.
- `web` et `program` sont décrits sous « Données ».
- `format` : version du format, 1 par défaut. Un format plus récent que Berth est refusé avec « Ce widget demande une version plus récente de Berth ».
- Un champ inconnu est ignoré. Une erreur s'affiche en français dans les réglages, avec le nom du champ.

### view.js

```js
export function render(tile, { size, now, settings, data, send }) { … }
```

- Berth appelle `render` au départ, à chaque minute, et quand la taille, un réglage ou les données changent. `tile` est un élément vide au premier appel, qui couvre toute la carte avec une marge intérieure de 14 px ; un élément en `position: absolute; inset: 0` va donc jusqu'aux bords, comme l'illustration de League of Legends en partie. La vue peut le redessiner en entier ou le mettre à jour.
- `size` vaut `small`, `wide` ou `large`. La vue choisit sa présentation pour chaque taille déclarée.
- `data` vaut `{}` sans programme ni web, et tant que rien n'est arrivé.
- `send(nom, contenu)` interroge le programme et rend une promesse. Sans programme, elle est rejetée.
- Berth dessine la carte et fournit la police, les couleurs du thème (`--at-*`), le clair et le sombre, et les classes du mode « Sans fond ».
- Un auteur peut utiliser React ou TypeScript s'il compile lui-même vers un seul `view.js`.

## Isolation de la vue

La vue s'exécute dans une `iframe` en `sandbox="allow-scripts"`, dans la fenêtre de tuile existante. Berth sert le dossier par un protocole à lui, avec une CSP propre : scripts et images du dossier, images `data:`, aucun réseau. La page de Berth n'autorise que ce protocole dans `frame-src`, ce qui empêche aussi la vue de naviguer ailleurs. Les échanges passent par `postMessage`, avec une petite page d'amorçage écrite par Berth.

L'amorçage relaie ce qui n'atteint plus la tuile : glisser (sauf sur un `<button>`), clic droit, entrée et sortie du pointeur.

Chaque widget a sa propre adresse (`berth-widget.<id>-widget.localhost`), donc son propre processus : une vue figée n'arrête pas les autres. Un script injecté dans tous les cadres retire WebRTC, que la CSP ne couvre pas.

**Essayé au lot 0 (2026-12-30).** wry injecte bien `invoke` et la clé de Tauri dans le cadre, mais aucune commande n'aboutit. Le lot 1 doit remplir les cinq exigences du compte rendu, dont l'arrêt du processus d'une vue figée et la vérification des gestes qu'une vue annonce. Voir `docs/recette/2026-12-30-external-widget-frame.md` et l'ADR 0022.

Si la vue lève une erreur ou ne charge pas, la tuile affiche « Ce widget a rencontré une erreur » et son menu continue de marcher.

## Données

### Depuis une adresse web

```json
"web": { "scores": { "url": "https://api.exemple.com/scores?equipe={equipe}", "everyMinutes": 5 } }
```

Berth fait un `GET` tant qu'une tuile est posée, et la vue reçoit `data.scores`. HTTPS seulement, une minute au moins entre deux appels, réponse JSON de 1 Mio au plus, redirection permise vers le même hôte seulement. `{equipe}` insère un réglage encodé, dans le chemin, les paramètres ou un en-tête (`"headers": { "X-Api-Key": "{cle}" }`), jamais dans l'hôte. En cas d'échec, la dernière valeur reste.

### Depuis un programme

`program` nomme un fichier du dossier. Berth choisit le lanceur d'après l'extension :

| Extension | Lanceur | À installer sur le PC |
| --- | --- | --- |
| `.exe` | direct | rien |
| `.ps1` | Windows PowerShell, sans profil, sortie en UTF-8 | rien |
| `.js`, `.mjs` | `node` | Node.js |
| `.py` | `py`, sinon `python` | Python |

Un lanceur absent donne un message clair, par exemple « Node.js n'est pas installé sur ce PC ».

Le dialogue se fait en JSON, une ligne par message, en UTF-8 :

```
Berth → programme   {"type":"start","settings":{…},"dataDir":"…"}
                    {"type":"settings","settings":{…}}
                    {"type":"action","id":7,"name":"image","payload":{…}}
programme → Berth   {"type":"data","data":{…}}
                    {"type":"reply","id":7,"result":…}   ou   {"type":"reply","id":7,"error":"…"}
```

- Un programme par widget, pas par tuile. Il démarre quand une première tuile est posée et s'arrête quand la dernière part : Berth ferme son entrée, puis le termine après 3 s.
- `dataDir` (`%LOCALAPPDATA%\Berth\widget-data\<id>`) est à lui, pour un cache par exemple.
- Berth lance une copie du dossier, prise dans `%LOCALAPPDATA%\Berth\widget-run\<id>`, qui est aussi son dossier courant : Windows interdit d'écraser un `.exe` en marche, et l'auteur doit pouvoir recompiler sur place.
- Il tourne sans fenêtre. Il est attaché à un job Windows, pour ne jamais survivre à Berth, même après un plantage.
- `data` : 64 Kio au plus et une mise à jour par seconde, comme les sources actuelles ; la dernière valeur gagne. `reply` : 4 Mio au plus, attendue 10 s. Les images passent par là, comme `image` aujourd'hui.
- S'il s'arrête seul, Berth le relance après 5 s, 30 s, puis 5 min. Après cinq échecs de suite, la tuile affiche « Le programme de ce widget s'est arrêté » avec un bouton « Relancer ».
- Une ligne invalide est ignorée et notée. Sa sortie d'erreur va dans un journal par widget, de taille bornée, que les réglages permettent d'ouvrir.

`web` et `program` peuvent coexister ; le nom `program` est réservé dans `web`. Avec `program` seul, `data` est l'objet envoyé par le programme. Avec les deux, il est sous `data.program`.

Les données externes ne vont qu'aux tuiles du widget concerné, pas dans le snapshot envoyé à toutes les fenêtres. Le snapshot porte la liste des widgets installés, leur état et leurs réglages.

## Installer et gérer

Deux chemins : déposer le dossier, ou choisir un `.zip` avec « Installer un widget… ». Le `.zip` contient `widget.json` à sa racine ou dans un unique dossier. Berth refuse les chemins qui sortent du dossier et les archives de plus de 100 Mio décompressées. Si le widget existe déjà, il demande avant de le remplacer et garde ses réglages.

La page Widgets des réglages gagne un groupe « Widgets installés » :

```
Widgets installés
  Mon jeu             1.0.0 · Joffrey            [Désinstaller]
  Compte à rebours    1.0.0                      [Désinstaller]
  Scores              1.2.0 · inactif            [Autoriser…] [Désinstaller]
  Mon essai           « sizes » est absent de widget.json
  [Installer un widget…]   [Ouvrir le dossier]
```

Une section par widget qui a des réglages suit, comme pour Météo, et le clic droit y mène. Désinstaller demande confirmation, puis supprime le dossier, les réglages, l'accord et `dataDir`. Les tuiles déjà posées deviennent « Widget indisponible », comme aujourd'hui.

Les widgets installés apparaissent dans la galerie avec les autres. Berth remarque en moins de 3 s un dossier ajouté ou modifié et recharge la vue ou le programme : l'auteur enregistre et voit le résultat.

### L'accord

Un widget avec `program` ou `web` reste inactif jusqu'à l'accord. Berth le demande à l'installation d'un `.zip` et à l'ajout depuis la galerie :

> **Autoriser « Mon jeu » ?**
> Ce widget lance un programme sur ce PC (`mon-jeu.exe`). Il peut faire tout ce que vous pouvez faire. Berth ne l'a pas vérifié : n'acceptez que si vous faites confiance à son auteur.
> [Annuler] [Autoriser]

Pour `web`, la fenêtre liste les hôtes. « Annuler » laisse le widget installé mais inactif. Une tuile inactive affiche « Ce widget attend votre accord » avec un bouton « Autoriser… », que l'on retrouve dans les réglages. C'est aussi ce que montre une tuile déjà posée quand on dépose un dossier ou que `widget.json` change : la fenêtre ne s'ouvre jamais d'elle-même.

L'accord vaut pour ce programme et ces hôtes ; si `widget.json` les change, le widget redevient inactif jusqu'à un nouvel accord. Il ne le redevient pas quand seul le contenu des fichiers change. Un widget sans programme ni web ne demande rien : il ne peut appeler ni Berth ni un site. Une fuite par nom de domaine reste possible, limitée à ses propres réglages.

## Documentation

- `docs/external-widgets.md` : une page qui se suffit, assez précise pour être donnée à une IA avec « fais-moi un widget qui… ». En français, contrairement au reste de la documentation technique, car elle vise des utilisateurs.
- Deux exemples testés dans `examples/widgets/` : `compte-a-rebours` (vue et réglages) et un widget avec un script PowerShell.
- `docs/widgets.md` reste le guide des widgets livrés avec Berth, et dit quand choisir l'un ou l'autre : livré s'il sert à la plupart des gens, externe sinon.

## Lots

| Lot | Contenu | Fini quand |
| --- | --- | --- |
| 0 | Essai jetable de l'isolation dans une tuile | une vue hostile ne peut appeler aucune commande, joindre le réseau ni naviguer ; glisser, clic droit, zoom de 75 à 150 % et verre marchent |
| 1 | Dossier, vue, réglages, galerie, installation, documentation | le compte à rebours s'installe, se règle et s'affiche en trois tailles |
| 2 | Programme, web, accord | l'exemple PowerShell marche ; aucun programme ne reste après l'arrêt ou un plantage de Berth |

Le lot 0 a été essayé sur une machine Windows de GitHub, à la demande du propriétaire, qui ne voulait pas d'essai sur son laptop ; le lot 1 ne commence qu'après. Les lots 1 et 2 sont chacun une livraison.

**Maquette :** `docs/mockups/berth-external-widgets.html`, validée par le propriétaire le 2026-12-30. Elle fait foi pour la disposition et les textes. Elle précise trois points :
- l'accord se donne toujours dans la fenêtre de réglages : « Autoriser… » sur une tuile et « Ajouter » dans la galerie y mènent ;
- la galerie finit par une carte « Un autre widget », qui ouvre l'installation ;
- une tuile en erreur a un bouton « Recharger ».

## Laissé au constructeur

La façon de surveiller les dossiers, la forme des messages `postMessage`, le découpage des modules, la place des réglages externes dans le schéma versionné, l'aperçu dans la galerie, les textes d'erreur exacts. Les règles d'`AGENTS.md` tiennent : `berth-core` sans Windows ni réseau, `unsafe` dans `berth-shell` seulement (dont le job Windows).
