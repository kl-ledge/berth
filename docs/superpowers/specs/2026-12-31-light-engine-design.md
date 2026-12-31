# Berth : un moteur plus léger pour les fenêtres et les widgets importés

Date : 2026-12-31 · État : validé par le propriétaire le 2026-12-31, seuil de 15 Mo, pertes du format et refus des anciens formats compris.

« Propriétaire » marque ce qu'il a décidé. Le reste est proposé, à corriger à la relecture. Ce document s'appuie sur un prototype essayé sur un vrai PC ; ses mesures et le protocole sont dans [`docs/recette/2026-12-31-light-engine-protocol.md`](../../recette/2026-12-31-light-engine-protocol.md) (« le protocole »). Il change les conceptions du [30 décembre](2026-12-30-external-widgets-design.md) et du [31 décembre](2026-12-31-widget-surfaces-design.md) sur la façon dont une vue tourne. Tailles, réglages, programmes, accord, secrets et installation ne changent pas.

## Intention (propriétaire)

Rendre Berth et ses widgets beaucoup moins gourmands en mémoire, avant de sortir cinq widgets dans un dépôt à part. Aucun widget importé n'existe encore : le format peut changer, et le moteur de Berth aussi.

## Buts

- Même bureau, au moins 300 Mo de moins après le démarrage. Prototype : 789 → 456 Mo.
- Un widget importé coûte à peu près une fenêtre de tuile, rien de plus.
- Une panne d'affichage se répare seule, sans bureau vide.
- Une vue de widget reste incapable de toucher au PC, au réseau ou à Berth.
- Un agent qui n'a que le guide écrit un widget correct.

## Hors périmètre

- La sortie des cinq widgets : sa propre conception, après ce travail.
- Réécrire Berth sans WebView2.
- Une seule fenêtre pour toutes les tuiles : l'ADR 0001 dit pourquoi (déplacement, ordre des fenêtres).

## À éviter absolument

- Une panne qui laisse la barre ou les tuiles en erreur.
- Du code de widget qui s'exécute dans une page de Berth.
- Un code de widget moins enfermé qu'aujourd'hui, même pour gagner de la mémoire.
- Une option de navigateur que Microsoft déconseille en production.

## Approches considérées

**Les fenêtres.**
- **A. Un seul moteur d'affichage, par `NewWindowRequested`. Retenue.** Voie documentée de WebView2, 333 Mo gagnés. Il faut construire la reprise après une panne.
- B. L'option `--process-per-site`. Une ligne, même gain, mais déconseillée en production.
- C. Rester comme aujourd'hui. Une panne ne touche qu'une fenêtre, au prix de 35 à 60 Mo par fenêtre.

**Les widgets importés.**
- **A. La vue dans QuickJS, son HTML filtré et dessiné par Berth. Retenue.** 0,16 Mo par widget. Une vue ne manipule plus la page elle-même.
- B. Garder le cadre. Tout le web est permis, mais environ 65 Mo par tuile importée, et la barre a besoin d'une fenêtre cachée.
- C. Un format sans code (gabarits). Le plus sûr, mais trop pauvre pour League of Legends ou Ledge.

## 1. Les fenêtres partagées

Une page cachée et presque vide, `host.html`, est chargée en premier. Berth crée ses fenêtres comme aujourd'hui, mais vides et dans l'environnement de cette page, qui leur donne ensuite leur adresse par `window.open`. Elles tournent alors toutes dans le même moteur.

- **Un seul point de passage** : toute fenêtre se crée par une même fonction. Elle ne demande l'adresse que lorsque Tauri connaît la fenêtre : le prototype a montré que la demande peut arriver trop tôt.
- **Partagées** : tuiles, barres, dock, menus, panneaux, recherche, aperçus, pastille, poignée, infobulle, le propriétaire caché des barres et, jusqu'au lot 2, la fenêtre cachée `external-bar`.
- **À part** : Réglages, Galerie, Quoi de neuf. Elles sont lourdes et rares. Les fermer rend leur mémoire, et la page qui donne les accords ne partage pas son moteur avec les tuiles.
- **Droits** : chaque fenêtre garde son nom et ses droits Tauri actuels.

**Ce que le partage coûte.** Les pages partagées attendent leur tour : une page lente ralentit les autres. Le dock doit rester aussi fluide qu'avant pendant qu'une recherche s'affiche. C'est un critère de validation (V6).

### La reprise après une panne

Aujourd'hui, seule la fenêtre cachée de la barre sait qu'une page est morte. Désormais, toutes le savent.

1. Le moteur meurt. Les fenêtres le signalent presque ensemble ; Berth n'y voit qu'une seule panne.
2. La page cachée est refaite, puis chaque fenêtre retrouve sa page. Les fenêtres elles-mêmes restent en place si WebView2 le permet, pour que la place réservée à la barre ne bouge pas ; sinon elles sont recréées. Le lot 0 a tranché : recharger suffit, elles restent en place.
3. Les fenêtres passagères (menu, panneau, recherche, aperçu) sont fermées, pas rouvertes.
4. Pendant ce temps, une fenêtre reste vide et transparente : jamais la page d'erreur d'Edge.
5. Objectif : tout est revenu en moins de 5 secondes.

**Trois pannes en deux minutes**, ou une page cachée qui ne se charge pas en 10 secondes : Berth repasse en fenêtres séparées jusqu'à son prochain démarrage, et l'écrit dans son journal. Il prend plus de mémoire, mais il marche. Ce filet sert aussi si une mise à jour de WebView2 casse le partage.

Une page partagée figée (boucle sans fin dans Berth) fige tout. Berth demande un signe de vie à la page cachée chaque seconde ; dix sans réponse valent une panne. Une veille du PC ne compte pas.

**Un widget qui fait tomber l'affichage.** Son code tourne ailleurs, mais son dessin passe par le moteur partagé : un SVG démesuré peut le figer, puis recommencer à chaque retour. Donc :

- un dessin a 5 000 éléments au plus, et 512 Kio ; au-delà il est refusé, comme une erreur de la vue ;
- après une panne, les widgets importés reviennent en dernier, un par un, chacun une fois le précédent affiché ;
- une panne dans les 5 secondes qui suivent le dessin d'un seul widget importé lui est attribuée. À la deuxième, il n'est plus dessiné : sa tuile montre « Ce widget a rencontré une erreur » et « Recharger ». Berth s'en souvient après un redémarrage, jusqu'à « Recharger » ou un changement de ses fichiers ;
- une panne attribuée à un widget ne compte pas parmi les trois qui séparent les fenêtres.

Si c'est le navigateur entier qui meurt, et pas seulement le moteur d'affichage, tout est recréé, fenêtres comprises.

## 2. Le petit moteur

`berth.exe --widget-engine` fait tourner toutes les vues importées avec QuickJS (bibliothèque `rquickjs`). Il est lancé au premier widget importé affiché et arrêté 10 secondes après le dernier. Berth et lui se parlent par lignes JSON.

- **Un espace par usage** : chaque tuile, la barre et l'aperçu ont leur copie de la vue, avec leurs propres variables, comme aujourd'hui. 32 Mo au plus chacun, et 64 Mo pour tous ceux d'un même widget. Si l'ensemble dépasse 200 Mo, le plus gros est arrêté : les 256 Mo du processus ne sont jamais atteints par un innocent.
- **Rien d'extérieur** : ni réseau, ni disque, ni minuterie, ni commande de Berth. Le texte des modules lui est donné par Berth.
- **Un processus enfermé.** QuickJS est écrit en C, et une faille pourrait laisser sortir un widget. Le cadre actuel profite de l'enfermement de Chromium ; le petit moteur doit avoir le sien : AppContainer sans aucune capacité, aucun processus enfant, 256 Mo au plus, et fin avec Berth. **Si cet enfermement ne tient pas, ce lot n'est pas publié.**

| Ce qui arrive | Ce que fait Berth |
| --- | --- |
| Un appel dépasse 500 ms de temps de processeur | il est arrêté, et l'espace refait au prochain appel. Compter le processeur, pas l'horloge, évite de punir un widget sur un PC chargé |
| La vue lève une erreur | le dernier dessin reste ; sans dessin, la carte actuelle « Ce widget a rencontré une erreur » avec « Recharger » ; l'erreur va au journal du widget |
| Trois appels de suite arrêtés | la tuile montre « Recharger », comme aujourd'hui pour une vue figée |
| Le moteur meurt | il est relancé et tout est redessiné. Le widget en cours à ce moment est noté ; à la troisième fois en deux minutes, lui seul est arrêté |

## 3. Le format 6

```js
let detail = false;

export function render({ cols, rows, width, height, now, settings, data, sent }) {
  return `
    <style>.big { font-size: 32px; font-weight: 600 }</style>
    <div class="big">${berth.number(data.libre)} Go</div>
    ${detail ? `<div>${berth.text(settings.titre)}</div>` : ""}
    <button data-do="detail">Détail</button>
    <button data-send="mesurer" data-payload='{"disque":"C"}'>Mesurer</button>`;
}

export function on(name, payload) {
  if (name === "detail") detail = !detail;
}
```

- `render` **rend du HTML** au lieu de remplir `tile`. Il est appelé dans les mêmes cas qu'aujourd'hui : ouverture, chaque minute, taille, réglage, données. Plus au changement de thème : les variables de couleur suffisent. Il n'est pas `async`, et `size` disparaît au profit de `cols` et `rows`. 512 Kio de HTML au plus.
- `now` reste une `Date`.
- **`data-do`** appelle `on` dans la vue, puis redessine. **`data-send`** envoie une action au programme. Les deux ne marchent que sur un `<button>` ; `data-payload` est du JSON, 64 Kio au plus.
- `sent` dit où en est la dernière action de cette tuile : `null`, `{ name, state: "waiting" }` ou `{ name, state: "failed", error }`. Une réussite le remet à `null`, et la dernière donnée du programme est donnée dans le même appel, sans attendre la cadence d'une par seconde. Le programme envoie donc ses nouvelles données **avant** sa réponse. Tant qu'une action attend, un autre `data-send` de cette tuile est ignoré. Un échec reste jusqu'à l'action suivante.
- `bar` garde son contrat actuel, sans être `async`. Elle tourne dans le petit moteur ; la fenêtre cachée de la barre disparaît.
- `import` d'autres modules `.js` du dossier : permis. Images : `<img src="images/x.png">`, servies par Berth depuis le dossier, ou `data:`. `url(…)` est refusé partout dans le style, sauf `url(#…)` dans un SVG : une image de fond est un `<img class="berth-backdrop">`.

**Les fonctions données.** QuickJS n'a pas `Intl`. Berth donne, en français :

| Fonction | Rend |
| --- | --- |
| `berth.text(s)` | le texte, sûr dans du HTML et dans un attribut |
| `berth.number(n, décimales = 0)` | `11 300`, `2,4` |
| `berth.date(d, forme = "long")` | `"long"` : `samedi 13 février` ; `"short"` : `sam. 13 févr.` ; `"numeric"` : `13/02/2027` ; `"weekday"` : `samedi` ; `"month"` : `février 2027` |
| `berth.time(d)` | `09:05` |
| `berth.ago(d, now)` | `à l'instant`, `il y a 2 min`, `il y a 3 h`, `il y a 4 j` |

`d` est une `Date` ou des millisecondes ; une valeur illisible rend un texte vide. L'heure locale et l'heure d'été doivent être justes, y compris pour une date passée ou future : c'est vérifié sous Windows.

**Ce qu'une vue perd** :
- canvas, bibliothèques de page (React, graphiques), polices et feuilles `.css` du dossier : `<style>` et SVG restent ;
- minuteries et `requestAnimationFrame` : les animations CSS restent. Un chronomètre à la seconde n'est pas possible sans programme ; une cadence pourra être ajoutée plus tard sans rien casser.

**Les anciens formats.** Une vue de format 1 à 5 est refusée : « Ce widget est écrit pour une version plus ancienne de Berth. » `widget.json` ne change que par `"format": 6`. Le compte à rebours et le disque, exemples du guide, sont réécrits. Garder les deux moteurs doublerait le code pour des widgets qui n'existent pas.

## 4. Du HTML à la tuile

Une vue peut rendre n'importe quoi. Trois barrières, chacune suffisante contre un script :

1. **Le filtre.** Le HTML est lu dans un document inerte. Berth recopie un à un les éléments et attributs d'une liste permise, et rien d'autre. Il ne retransforme jamais le résultat en texte, ce qui écarte les pièges de relecture. Ni script, ni `on…`, ni lien, formulaire, cadre, `foreignObject`, ni adresse extérieure.
2. **La politique de la page.** `script-src 'self'` refuse tout script ajouté, `img-src` toute image d'Internet : il ne gagne qu'une adresse, celle, fixe et locale, d'où Berth sert les images des widgets. `style-src 'self'` ne bouge pas : le style d'une vue est posé par le code de Berth, pas par une balise. `frame-src` devient `'none'`, puisqu'il n'y a plus de cadre.
3. **La boîte.** Le contenu vit dans un shadow root, lui-même dans un élément de Berth en `contain: strict` que le style du widget ne peut pas atteindre. Un style posé sur `:host` ne libère donc rien. Dans l'aperçu, la boîte n'accepte ni souris ni clavier.

Un nouveau dessin ne remplace que ce qui a changé : sinon une animation repartirait de zéro chaque minute et un bouton disparaîtrait sous le doigt. Un HTML identique ne change rien.

Clic, déplacement et clic droit passent par le code des widgets intégrés, puisque la page est maintenant celle de Berth. Les classes `berth-inset`, `berth-track`, `berth-filled` et `berth-backdrop` gardent leur effet dans la boîte.

Disparaissent : `frame.js`, `FrameHost`, la fenêtre cachée de la barre, l'arrêt forcé des cadres et la transmission des gestes.

## 5. La mémoire dans la durée

Un Berth 0.29.0 relancé est passé de 757 à 1 032 Mo en 17 minutes, sans qu'on y touche exprès. Presque tous ses moteurs d'affichage ont pris environ 20 Mo chacun ; le GPU et le navigateur, presque rien. La cause n'est pas prouvée. Si chaque moteur grossit de la même façon, n'en avoir qu'un réduit aussi cette montée. Le lot 0 l'a mesuré : la montée reste, environ 215 Mo, dans le moteur partagé. L'écart avec aujourd'hui se maintient autour de 400 Mo. Sa cause est cherchée dans le lot 1, avant de le publier.

## 6. Valider

Le protocole fait foi. Il change sur trois points :

- **M2 passe de 10 à 15 Mo par tuile importée.** Le prototype donne 13 Mo, et c'est la fenêtre qui coûte. Descendre plus bas demanderait une fenêtre commune à plusieurs tuiles. Seuil relevé après la mesure, accepté par le propriétaire.
- **M7, nouveau** : 30 minutes après le démarrage, au moins 400 Mo de moins que la 0.29.0 dans le même état.
- **V6, nouveau** : le dock et ses animations restent fluides. Même geste enregistré sur la 0.29.0 et sur la nouvelle version : le dock est survolé pendant que la recherche puis un panneau s'ouvrent, dix fois. 95 % des images arrivent dans un délai au plus 20 % plus long qu'avant, et aucune n'attend 100 ms si ce n'était pas déjà le cas.
- **S9, nouveau** : un widget dont le dessin fait tomber l'affichage est écarté à la deuxième panne, et l'est encore après un redémarrage.

L'essai hostile sur GitHub est réécrit pour le format 6 : filtre, évasion du style, boucle, mémoire, mort du petit moteur, et preuve que son processus n'atteint ni le réseau ni les fichiers de la personne.

## 7. Lots

| Lot | Contenu | Fini quand |
| --- | --- | --- |
| 0. Vérifier | Avec le prototype : mémoire sur 30 minutes, reprise après une panne, menus et panneaux partagés, petit moteur enfermé | chaque réponse est écrite dans le protocole. Un non fait revenir à ce document |
| 1. Partager | Fenêtres partagées, reprise, retour aux fenêtres séparées | M3 à M7, V2, V6, S7 et S8 tenus, et l'essai hostile actuel toujours vert, puisque les cadres existent encore ; publiable seul |
| 2. Petit moteur | Format 6, filtre, barre, aperçu, guide, exemples, retrait des cadres | M1, M2, V1, V3 à V5, S1 à S6 et S9 tenus ; publiable seul |
| 3. Sortir les widgets | Conception à part | |

Le lot 1 profite tout de suite à tout le monde, sans rien changer pour les widgets. V1 porte ici sur les deux exemples et sur Avions, réécrit pour l'essai seulement ; les cinq widgets relèvent du lot 3.

## Laissé au constructeur

Le découpage des fichiers, la forme des messages entre Berth et le petit moteur, la liste exacte des éléments permis (partir de celle du prototype), la façon de comparer deux dessins, et les ADR à écrire : fenêtres partagées et petit moteur, qui remplace la partie « cadre » de l'ADR 0022.
