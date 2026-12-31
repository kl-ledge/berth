# Berth — un widget importable complet : tuile, barre, réglages, données

Date : 2026-12-31 · État : validé par le propriétaire le 2026-12-31, maquette comprise.

« Propriétaire » marque ce qu'il a décidé le 2026-12-31. « Proposé » marque les choix du rédacteur, à corriger à la relecture. Ce document complète la [conception des widgets externes](2026-12-30-external-widgets-design.md), appelée ici « la spec du 30 ». Tout ce qu'il ne change pas y reste valable, en particulier l'isolation de la vue, le dialogue avec un programme et l'accord.

## Intention (propriétaire)

Sortir de Berth les widgets qui ne servent qu'à certains (Avions, League of Legends, Mercedes, Ledge, Missions OpenRig) vers un dépôt de widgets importables. Avant cela, compléter Berth pour qu'un widget importable fasse tout ce que fait un widget intégré, et préparer le dépôt pour que les agents des utilisateurs écrivent leurs propres widgets.

## Buts

- Un même widget s'affiche en tuile et dans la barre du haut.
- Une tuile a la taille que l'on veut, en cases entières de la grille.
- Chaque widget a sa page dans les réglages, dessinée par Berth.
- Les cinq widgets à sortir peuvent s'écrire dans ce format sans rien perdre et sans autre changement de Berth.
- Un agent qui n'a que le dépôt de widgets écrit un widget correct.

## Hors périmètre

- **La migration des cinq widgets** : une conception à part, après celle-ci. Voir « Ce que la migration demandera ».
- Changer les widgets standards : Horloge, Météo, Musique, Calendrier, Système et Réseau restent intégrés, avec leurs trois tailles (proposé).
- L'appel d'une adresse web sans programme (`web`, spec du 30) : aucun des cinq n'en a besoin. Il reste prévu et refusé avec le message actuel (proposé).
- Boutique, installation depuis une adresse, mise à jour automatique des widgets.
- Réglages propres à chaque tuile.

## À éviter absolument

Les interdits de la spec du 30, et :

- qu'un mot de passe soit gardé, écrit dans un journal ou visible d'une vue ;
- qu'un widget installé dessine lui-même dans la barre ou dans un formulaire de réglages ;
- que les tuiles et les réglages déjà en place soient perdus à la mise à jour de Berth.

## Approches considérées

**Qui dessine les réglages.**
- **A. Berth, depuis `widget.json`. Retenue par le propriétaire.** Des écrans cohérents, faciles à écrire pour un agent, et le mot de passe est saisi dans Berth. Un type de réglage absent demande une évolution de Berth.
- B. Le widget, avec sa propre page. Liberté totale, mais des styles disparates et un mot de passe tapé dans du code non vérifié.

**Qui dessine la ligne de barre (proposé).**
- **A. Berth, depuis une description que rend le widget. Retenue.** La hauteur, les couleurs et les coupures sont toujours justes.
- B. La vue, dans un cadre visible de la barre. Plus libre, mais il faudrait mesurer sa largeur, et une vue figée laisserait un trou dans la barre.

## 1. Les tailles

```json
"sizes": ["1x1", "2x1", "2x2", "1x4"]
"sizes": { "min": "1x1", "max": "4x4" }
```

- Colonnes puis lignes, de 1 à 8 chacune. La liste donne les tailles exactes ; `min` et `max` permettent toutes celles entre les deux, colonnes et lignes séparément.
- `small`, `wide` et `large` restent acceptés et valent `1x1`, `2x1` et `2x2`. Un widget existant marche sans changement.
- `render` reçoit en plus `cols`, `rows`, `width` et `height` (la place du contenu en pixels à 100 % : `cols × 156 − 44` et `rows × 164 − 44`). `size` reste, avec la plus grande des trois anciennes tailles qui tient (`small` pour 1×4).
- Dans Berth, une taille devient un couple colonnes, lignes. Le schéma des réglages augmente d'une version et convertit les tuiles posées.
- Placement : la pastille et le clic droit gardent la règle actuelle, une tuile qui n'a pas la place à sa case va à la case libre la plus proche. Avec la poignée, la tuile ne bouge pas : une taille qui recouvre une autre tuile est refusée. Un ajout prend la plus petite taille permise, en surface.
- Si la grille d'un écran est plus petite que la tuile, Berth l'affiche à la plus grande taille permise qui tient, sinon il ne l'affiche pas. La taille enregistrée ne change pas et revient avec la place (proposé).

**Changer la taille.** Une poignée au coin bas droit apparaît au survol d'une tuile qui a plusieurs tailles, widgets de Berth compris, sauf disposition verrouillée. Pendant le geste, le cadre d'aperçu existant (accent, voile d'accent) montre la taille en cases. Il devient pointillé quand la taille n'est pas permise ou que la place est prise ; relâcher ne change alors rien. Échap annule. La pastille et le clic droit gardent les tailles en un clic : celles de la liste, six au plus ; pour `min`/`max`, celles permises parmi 1×1, 2×1, 2×2, 1×4, 2×4 et 4×2. Le clic droit reste le chemin au clavier.

## 2. La barre du haut

```json
"bar": { "hint": "Sessions d’agents" }
```

`bar` annonce que `view.js` exporte aussi `bar`. `hint` : 40 caractères au plus, montré dans les réglages et l'éditeur de la barre.

```js
export function bar({ now, settings, data }) {
  return {
    parts: [
      { icon: "M8 6h8…", tone: "accent" },
      { text: "Nova", strong: true },
      { text: "Fusionner feat/lot-4 ?", tone: "soft", shrink: true },
      { badge: "+1" },
    ],
    title: "Nova attend une réponse",
    menu: [{ label: "Ouvrir Ledge", action: "open-app", payload: {}, icon: "M7 17 17 7…", disabled: false }],
  };
}
```

- `tone` : `normal`, `soft`, `accent`, `success`, `warning` ou `error`. `shrink` : ce texte se coupe en premier. Huit éléments et 200 caractères par texte au plus ; douze entrées de menu.
- `null` retire le widget de la barre tant qu'il n'a rien à dire.
- Une valeur qui ne suit pas ces règles, ou une erreur, laisse la dernière bonne ligne ; sans aucune, l'icône et le nom du widget en texte secondaire. Berth l'écrit dans le journal du widget.
- Une vue figée est un autre cas (choix du propriétaire, le 31) : la barre montre l'icône et le nom, et son menu propose « Recharger ». Une ancienne ligne pourrait être fausse sans que personne le sache.
- Dans une entrée de menu, `label` et `action` sont obligatoires ; `payload`, `icon` et `disabled` facultatifs.
- Berth appelle `bar` au départ, à chaque minute, et quand un réglage ou les données changent, même sans tuile posée. La fonction tourne dans un cadre invisible, avec la même isolation qu'une tuile et l'arrêt d'une vue figée, à étendre hors des tuiles.
- Le menu montre ces entrées, puis « Réglages de <nom>… », puis les entrées communes d'aujourd'hui. Une entrée envoie `action` au programme ; sans programme, `menu` est ignoré.
- Quand une nouvelle ligne demande l'attention, `flash: true` la fait clignoter une fois (300 ms), comme Ledge aujourd'hui ; rien si les animations sont réduites.
- L'ordre dans la barre, son éditeur et la page « Barre du haut » traitent un widget installé comme les autres.

## 3. La page de réglages

Maquette : [`docs/mockups/berth-widget-page.html`](../../mockups/berth-widget-page.html). Elle fait foi pour la disposition et les textes.

La page Widgets devient une liste : les réglages communs, les widgets installés, puis ceux livrés avec Berth. Chaque ligne ouvre la page du widget, avec un retour « Widgets ». La page contient :

1. **L'aperçu** : la vraie vue, dans la taille choisie ou en barre.
2. **Affichage** : l'interrupteur de la barre, les tuiles posées, « Ajouter une tuile ».
3. **Réglages** : ce que déclare `settings`, puis `note`. Sans réglage : « Ce widget n'a rien à régler. »
4. **À propos de ce widget** : l'accès autorisé et « Retirer l'accord », le journal, la version, « Désinstaller ». Un widget livré avec Berth n'a pas cette partie.

Un widget en erreur a aussi sa page, avec le message et « Désinstaller ». Les widgets livrés avec Berth gardent leurs formulaires actuels dans cette même page. Les liens existants (« Réglages de <nom>… », recherche de réglages) mènent à la page du widget.

L'aperçu place une vue inconnue dans la fenêtre de réglages. Il suit l'isolation d'une tuile, ne reçoit aucun geste, et n'est chargé qu'après l'accord, quand le widget en demande un. Le banc hostile (`external-frame`) doit le couvrir ; s'il ne passe pas, l'aperçu d'un widget installé devient son icône et son nom.

**Contrainte pour l'aperçu et la barre.** Aujourd'hui une page qui héberge une vue restreint définitivement son `frame-src` à un seul widget (`FrameHost.tsx`). La fenêtre de réglages et la barre en montrent plusieurs. Chaque vue doit donc garder une page hôte à elle seule ; élargir `frame-src` à `http:` est exclu. L'arrêt d'une vue figée (`external_stop`) n'accepte qu'une tuile et doit accepter ces hôtes. Tous les cadres d'un widget partagent un processus : figer l'un arrête aussi ses tuiles, qui montrent alors « Recharger ».

### Les réglages déclarés

S'ajoutent à `text`, `number`, `date`, `toggle` et `choice` :

| Type | Ce que Berth affiche | Valeur reçue par la vue et le programme |
| --- | --- | --- |
| `number` avec `slider`, `step`, `unit` | un curseur ; `min` et `max` obligatoires | le nombre |
| `choice` avec `optionsFrom` | la liste vient du programme | la valeur choisie, ou `null` |
| `place` | « Comme la météo », ou la recherche de ville de la météo, ou des coordonnées ; pas d'adresse | `{ name, lat, lon }` ou `null` |
| `secret` | un champ masqué, « Enregistrer », « Retirer » | la vue : rempli ou non ; le programme : la valeur |
| `account` | un formulaire, puis le compte et « Se déconnecter » | la vue : connecté ou non ; le programme : le secret |
| `info` avec `from` | une ligne de texte en lecture seule | rien |

- `default` : obligatoire pour les types actuels ; pour `place`, `"weather"` ou absent ; interdit pour `secret`, `account`, `info` et `choice` avec `optionsFrom`.
- `choice` : deux ou trois options forment des segments, davantage une liste.
- Pour tous : `help`, une ligne d'explication, et `when`, par exemple `{ "compte": true }`, qui n'affiche le réglage que si les autres ont ces valeurs. Un `secret` ou un `account` y vaut `true` ou `false`. Un réglage caché garde sa valeur.
- `optional: true`, pour un `secret`, ajoute « facultative ».
- `note`, à la racine du manifeste : une phrase sous les réglages, par exemple ce qui part sur Internet.
- `menu: true` reste réservé à `toggle` et `choice` avec `options`.
- Une seule entrée fausse et le widget est refusé, comme aujourd'hui.

## 4. Le programme

Le lancement, les lanceurs, le dialogue, les limites, la relance, la copie avant lancement et l'accord sont ceux de la spec du 30. Changements :

- **Quand il tourne** : une tuile est posée, ou le widget est dans la barre, ou sa page de réglages est ouverte. Il lui faut toujours l'accord. Il s'arrête 10 s après la fin de la dernière raison.
- **Les réglages dynamiques** : `{"type":"options","values":{"cars":[{"value":"…","label":"…"}]}}` et `{"type":"info","values":{"lastReading":{"text":"il y a 2 min","tone":"soft"}}}`. 100 options au plus. Berth les oublie quand le programme s'arrête, mais garde la valeur choisie.
- **Les secrets** : ils arrivent dans `start` et `settings`, sous `secrets`. Le programme peut remplacer celui d'un compte avec `{"type":"secret","setting":"compte","value":"…"}`, ou `null` si le service l'a refusé : la page redemande alors la connexion.
- **Le compte** : `fields` liste `email`, `username`, `password` ou `code`. À « Se connecter », Berth envoie `{"type":"signIn","id":8,"setting":"compte","fields":{…}}` et attend 60 s. La réponse est `{"secret":"…","label":"prenom@exemple.be"}`, ou une erreur en français, affichée sous le formulaire. Berth oublie aussitôt les champs. « Se déconnecter » supprime le secret, puis envoie `{"type":"signOut","setting":"compte"}`.
- **Les actions** : `send` depuis une tuile, ou une entrée du menu de la barre. `action` porte `from` : `tile` ou `bar`.
- Un secret est gardé dans le Gestionnaire d'identification de Windows, sous `Berth/widget/<id>/<réglage>`. Il disparaît à la désinstallation. Le journal ne contient jamais ce que Berth envoie au programme.

Un widget avec un `place` demande l'accord même sans programme : une vue peut laisser fuir ses réglages par un nom de domaine (ADR 0022), et ce peut être la position de la maison. Avant l'accord, le lieu n'est pas transmis.

Berth ne sait pas à quels sites un programme se connecte : la page montre seulement « Lance <programme> ». C'est à l'auteur de le dire dans `note`.

L'accord ajoute une ligne quand le widget déclare un `place` (« Il connaît le lieu choisi ») ou un `account` (« Il reçoit le mot de passe que vous tapez »). Il est redemandé quand `widget.json` ajoute un programme, un `place`, un `secret` ou un `account`.

## Compatibilité

Chaque lot de Berth augmente `format` : 2 pour les tailles, 3 pour la page et les réglages simples, 4 pour les programmes, comptes, secrets et lieux, 5 pour la barre. Un widget écrit le numéro de la nouveauté la plus récente qu'il utilise ; un Berth plus ancien répond « Ce widget demande une version plus récente de Berth ». Un manifeste qui utilise une nouveauté avec un numéro trop bas est refusé, avec le numéro à écrire, pour que l'auteur le voie avant ses utilisateurs. `check` le vérifie aussi. Sans `format`, un widget vaut 1 et marche comme avant.

La vue reçoit aussi les couleurs `--info`, `--success` et `--warning`, dont les widgets à sortir se servent (lot 1).

## 5. Le dépôt `kl-ledge/berth-widgets`

Public, licence MIT comme Berth (proposé). Aucun nom, hôte ni e-mail d'entreprise, commits compris.

```
README.md                    installer un widget, en faire un
AGENTS.md                    règles pour un agent ; CLAUDE.md y renvoie
.claude/skills/create-berth-widget/SKILL.md   la marche à suivre, de l'idée au .zip
docs/format.md               le guide du format, copié d'une version de Berth
schema/widget.schema.json    le schéma de widget.json, copié de même
templates/vue/               deux fichiers, sans données
templates/programme/         vue, barre, réglages et un script PowerShell
widgets/<id>/                un dossier par widget ; compte-a-rebours pour commencer
tools/widget.mjs             new, check, preview, pack
```

- **Une seule source pour le format** : le guide et le schéma sont écrits dans Berth, avec le code qui les applique. Le dépôt en garde une copie qui nomme sa version de Berth ; la CI vérifie qu'elle est identique.
- **`tools/widget.mjs`** : Node 22, sans dépendance. `check` vérifie le manifeste et les fichiers avec les messages de Berth. `preview` ouvre une page locale avec toutes les tailles, la barre et les réglages, en clair et en sombre, avec des données d'exemple lues dans `sample.json`. `pack` prépare le `.zip`. L'aperçu aide à dessiner ; il ne remplace pas l'essai dans Berth.
- **`AGENTS.md`** (en anglais, comme dans Berth) : le but, l'arborescence, les commandes, les règles d'une vue (couleurs par variables, textes insérés comme du texte, aucun réseau, états « chargement », « vide » et « erreur »), les règles d'un programme (s'arrêter quand l'entrée se ferme, ne rien écrire de secret), et la liste à cocher avant de livrer. Le skill guide l'agent : comprendre le besoin, choisir le modèle, déclarer les réglages, dessiner chaque taille, vérifier, emballer. Le guide du format reste en français.
- **Publier** : une étiquette `<id>-v<version>` construit le widget, son programme compris, et attache le `.zip` et son empreinte SHA-256 à une version GitHub.
- Un programme peut être dans n'importe quel langage. Les cinq widgets garderont Rust, pour réutiliser le code de Berth.

## Lots

| Lot | Contenu | Fini quand |
| --- | --- | --- |
| 1 | Tailles libres, poignée | un compte à rebours passe de 1×1 à 4×4 sur le bureau ; les tuiles d'avant n'ont pas bougé |
| 2 | Page par widget, types sans programme (`slider`, `help`, `when`, `note`) | chaque écran de la maquette sans programme est là ; le banc hostile couvre l'aperçu |
| 3 | Programme, accord, secrets, `place`, `account`, `optionsFrom`, `info` | l'exemple PowerShell marche avec un faux compte ; aucun programme ne survit à Berth ; aucun mot de passe sur le disque ni dans un journal |
| 4 | Barre du haut | le compte à rebours et l'exemple PowerShell sont dans la barre, sans tuile posée |
| 5 | Dépôt | un agent neuf, avec le dépôt seul, fait un widget avec réglages et barre qui passe `check` et s'installe |

Chaque lot de Berth est une PR et une livraison, avec sa documentation. Le dépôt est créé après le lot 1 avec le modèle `vue`, et complété après chaque lot suivant.

## Ce que la migration demandera

À traiter dans sa propre conception. Ce document garantit seulement que c'est possible :

- libérer les cinq identifiants, réservés aujourd'hui, en gardant tuiles, place dans la barre et réglages ;
- convertir les réglages, la clé adsb.lol et la connexion Mercedes déjà enregistrés ;
- ne jamais laisser une version de Berth sans le widget intégré ni son remplaçant ;
- retirer l'ancien code, environ 21 000 lignes avec les tests.

## Laissé au constructeur

La place exacte de la poignée (dans la carte ou dans une petite fenêtre, comme la pastille), sans gêner un clic du widget ; la forme enregistrée des tailles ; l'hôte du cadre invisible de la barre ; le chemin des données vers la barre et les réglages ; le découpage des modules ; les textes d'erreur exacts. Les ADR 0010, 0018 et 0022 sont à compléter. Les règles d'`AGENTS.md` tiennent.
