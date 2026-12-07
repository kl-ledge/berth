# Berth — contrat de widget ouvert aux contributeurs

Date : 2026-12-07 · État : approche choisie par le propriétaire (option 2), design à valider.

## Intention

Le propriétaire veut partager Berth. Un développeur qui le clone doit pouvoir écrire son propre widget et l'intégrer sans connaître le cœur : un dossier, une ligne d'enregistrement, un guide qui suffit. La livraison se fait par le code source (fork ou PR, Berth recompilé) — choix du propriétaire, option « A ». L'installation d'un widget dans un Berth déjà compilé (option « B ») n'est pas faite maintenant, mais le contrat ne doit pas la rendre impossible.

Ce design lève la ligne « widgets de tiers » du hors-périmètre de `2026-12-06-berth-shell-design.md` pour les widgets livrés par le code source.

## État actuel (main 41005f0)

- Le paquet `packages/widgets` est propre : un manifest par widget (`kind`, `name`, `description`, `sizes`, `select`, `Component`), un registre lu par la galerie et la fenêtre de tuile, aucune dépendance Tauri.
- Mais la liste des sortes de widgets existe trois fois : `WidgetKind` (TS, `snapshot.ts`), `KINDS` (`snapshotGuards.ts`), l'enum `WidgetKind` (Rust, `layout/place.rs`). Oublier `KINDS` fait rejeter tout le snapshot dès qu'une tuile de la nouvelle sorte existe : toutes les vues de Berth tombent à `null`.
- Les tailles déclarées par le manifest ne sont respectées que dans la galerie ; le menu clic droit et `Core::resize` acceptent les trois.
- Une donnée nouvelle demande cinq endroits : un champ dans `Core`, `snapshot.rs`, le miroir `snapshot.ts`, `snapshotGuards.ts`, la fixture `tests/fixtures/snapshot.json`, plus le producteur dans `apps/berth/src-tauri`.
- Les actions d'un widget passent par `WidgetActions`, une interface globale qui porte déjà des actions propres à la musique.

## Buts

- Ajouter un widget **sans données** = un dossier dans `packages/widgets/src/<id>/` + une ligne dans `registry.ts`. Aucun fichier Rust touché.
- Ajouter un widget **avec données** = ce dossier + un module source Rust dans `apps/berth/src-tauri/src/sources/<id>.rs` + une ligne d'enregistrement de cette source. Aucun champ ajouté au cœur, au snapshot, au miroir, aux gardes ni à la fixture.
- Un widget peut envoyer ses propres actions à sa source (ex. « ouvrir cette session ») sans élargir une interface commune.
- Une tuile dont la sorte n'existe plus (widget retiré d'une version, fork différent) ne casse rien : elle s'affiche comme « Widget indisponible » avec « Retirer ».
- Les tailles déclarées par le manifest sont respectées partout.
- Un guide en anglais, `docs/widgets.md`, et une commande `pnpm new-widget <id> [--source]` qui crée le squelette.
- Deux premiers widgets à source livrés sur ce contrat : **Système** et **Réseau** (§ 8). Ils prouvent le contrat de bout en bout et servent d'exemples au guide.

## Hors périmètre

- Charger un widget sans recompiler Berth (option B), signature, bac à sable.
- Des réglages par widget dans la page Réglages (le lieu météo reste un cas à part). Le guide dit comment s'en passer : la source lit sa propre configuration.
- Migrer météo et musique sur le nouveau contrat : elles gardent leurs champs dédiés (`weather`, `media`) et leurs actions (`mediaCommand`, `mediaArt`). Horloge et calendrier n'ont pas de données et suivent déjà le contrat.
- Un widget Ledge : mis de côté par le propriétaire le 2026-12-07, à reprendre plus tard.
- Les six autres idées de la toile de maquettes (horloges du monde, minuteur, notes, agenda, pull requests, depuis le démarrage).

## À éviter absolument

- Qu'un widget fautif, ou une donnée de source mal formée, fasse tomber le snapshot entier ou une autre vue que sa propre tuile.
- Qu'un contributeur doive lire le cœur (`berth-core`) pour écrire un widget.

## Approches considérées

1. **Guide + test de cohérence + commande de squelette**, sans changer l'architecture. Le moins de travail, mais 3 à 8 fichiers restent à toucher ; le test signale l'oubli sans le supprimer.
2. **Le registre TS est la seule source de vérité des sortes ; données génériques par widget ; source Rust par widget.** Retenue par le propriétaire : c'est la seule qui ramène l'ajout à « un dossier (+ une source) », et c'est la base d'une option B future.
3. **Comme 2, avec un dossier par widget qui contient aussi son Rust**, assemblé à la compilation. Un seul endroit par widget, mais un assemblage par script plus fragile. Écartée pour l'instant ; le passage de 2 à 3 reste possible.

## Design

### 1. La sorte de widget devient un identifiant libre

- Rust : `WidgetKind` passe d'une enum à `pub struct WidgetKind(String)` (`#[serde(transparent)]`). Le JSON des réglages ne change pas (`"clock"` reste `"clock"`) : pas de migration de schéma.
- Un identifiant valide suit `^[a-z][a-z0-9-]{1,31}$`. `widget_add` refuse le reste avec une nouvelle `Refusal::BadKind`.
- Le cœur ne connaît plus aucune sorte. `Settings::first_run` garde ses cinq tuiles de départ avec des constantes (`WidgetKind::new("clock")`).
- TS : `WidgetKind` devient `string` dans `snapshot.ts` ; `KINDS` disparaît de `snapshotGuards.ts`, qui ne vérifie plus qu'une chaîne non vide. Le type des identifiants connus reste dérivable du registre pour l'autocomplétion.

### 2. Tuile de sorte inconnue

`WidgetWindow` qui ne trouve pas de manifest affiche une petite tuile neutre « Widget indisponible · <id> » avec un bouton « Retirer » (désactivé quand la disposition est verrouillée). La tuile garde sa place : si le widget revient dans une version suivante, il réapparaît.

### 3. Tailles respectées partout

- Le menu clic droit croise `tile.canGrow` avec `manifestFor(tile.kind)?.sizes` ; les tailles non déclarées sont absentes du segment (pas seulement grisées).
- `Core` ne valide pas les tailles par sorte (il ne connaît plus les sortes) ; si une tuile enregistrée a une taille que le manifest ne déclare pas, la fenêtre de tuile rend le widget dans la plus grande taille déclarée qui tient, et le menu propose de revenir à une taille valide.

### 4. Données génériques : `snapshot.widgets`

- `Core` gagne `widget_data: BTreeMap<WidgetKind, serde_json::Value>` et `set_widget_data(kind, value)` / `clear_widget_data(kind)`.
- `Snapshot` gagne `widgets: BTreeMap<String, serde_json::Value>` ; le miroir TS : `widgets: Record<string, unknown>` ; la garde vérifie seulement que c'est un objet.
- Le manifest gagne un champ optionnel `parse(raw: unknown): D | null`. `select` reçoit le snapshot comme aujourd'hui ; un widget à données écrit `select: (s) => parse(s.widgets["<id>"])`. Une donnée invalide rend `null` pour cette tuile seulement, et le composant affiche son état vide.
- Taille : une source publie un état d'affichage, pas un journal. Le guide fixe une limite de 64 Kio sérialisés ; au-delà, `set_widget_data` refuse et journalise.

### 5. Sources Rust : `apps/berth/src-tauri/src/sources/`

- Un trait dans `sources/mod.rs` :

  ```rust
  pub trait Source: Send + Sync + 'static {
      /// The widget kind this source feeds, equal to the manifest's `kind`.
      fn kind(&self) -> &'static str;
      /// Runs the source; called once at startup on a dedicated OS thread, where
      /// blocking calls are allowed. Returns only when Berth quits.
      fn run(self: Arc<Self>, publisher: Publisher);
      /// Handles an action sent by the tile `tile` of this widget.
      fn action(&self, tile: InstanceId, name: &str, payload: serde_json::Value) -> Result<(), String> {
          let _ = (tile, name, payload);
          Err("no actions".into())
      }
  }
  ```

- Cycle de vie : `run` est appelé **une fois**, au démarrage, sur un thread OS à lui (`std::thread::spawn`), qu'il y ait des tuiles ou non. La source consulte `publisher.wanted()` (au moins une tuile de sa sorte existe) pour savoir si elle doit travailler, et peut l'attendre sans boucler avec `publisher.wait_wanted()`. Pas de `stop` : quand la dernière tuile part, la source cesse de publier d'elle-même.
- La dernière valeur publiée est **gardée** quand la dernière tuile est retirée : une tuile rajoutée montre aussitôt cette valeur, puis la suivante. Les données ne survivent pas à un redémarrage de Berth (le cœur ne les persiste pas).
- `Publisher` enveloppe l'`AppHandle` : `publish(value)` appelle `set_widget_data` puis **publie le snapshot sans resynchroniser les fenêtres** (barre, dock, recherche, tuiles ne bougent pas pour une donnée de widget). Une fonction `publish_snapshot_later` est ajoutée dans `app.rs` à côté de `sync_and_publish_later`. Débit borné : au plus une publication par seconde et par source, la dernière valeur gagne. Le guide le dit : une source publie un état d'affichage, rarement.
- L'enregistrement est une ligne par source dans `sources/mod.rs` (`pub fn all() -> Vec<Arc<dyn Source>>`), lancées dans `app.rs` après le cœur.
- Une source qui panique est isolée sur son thread (journalisé) ; la tuile garde la dernière valeur publiée.
- Seule règle tenue pour une future option B : tout ce qui passe entre widget et source (données, actions) est du JSON simple, rien de typé Rust entre les deux. La liste des sources fixée à la compilation est acceptée.

### 6. Actions propres à un widget

- `WidgetActions` gagne `send(name: string, payload?: unknown): Promise<void>`, liée par la fenêtre de tuile à la sorte **et à l'identifiant** de la tuile.
- Commande Tauri `widget_action(kind, tile, name, payload)` qui route vers `Source::action(tile, …)`. L'identifiant de tuile est là dès maintenant pour ne pas casser le contrat le jour où une tuile a ses propres réglages. Une sorte sans source, ou une action inconnue, rend une erreur journalisée côté vue.
- `openWidgetSettings`, `mediaCommand`, `mediaArt` restent tels quels.

### 7. Outils pour le contributeur

- `pnpm new-widget <id> [--source]` (script Node dans `tools/new-widget/`) : crée `packages/widgets/src/<id>/` (manifest, composant, test de rendu des tailles déclarées), ajoute la ligne au registre, et avec `--source` crée `sources/<id>.rs` et sa ligne d'enregistrement. Refuse un `id` invalide ou déjà pris.
- Tests de contrat qui tournent pour **chaque** entrée du registre (une boucle, plus un test par widget) : identifiant valide et unique, `sizes` non vide et sous-ensemble des trois, le composant rend sans erreur dans chaque taille déclarée avec `data = select(fixture)`.
- Test Rust : chaque `Source::kind()` est unique et a un manifest (le script compare la liste des sources au registre, via un fichier `kinds.json` généré par le test TS ou une lecture du registre par regex ; au choix du constructeur).
- `docs/widgets.md` en anglais : anatomie d'un widget, les deux exemples (horloge sans données, un widget d'exemple avec source), le contrat de taille et de grille, les règles (pas de réseau ni de Tauri dans le paquet, `now` pour le temps, vrais `<button>`), comment tester et faire un rendu, comment le proposer en PR. Le README et l'`AGENTS.md` du paquet renvoient vers lui.
- Le guide prend l'horloge comme exemple sans données et **Système** comme exemple avec source (§ 8).

### 8. Widgets Système et Réseau

Deux widgets à source, en **petite et large** seulement (`sizes: ["small", "wide"]` : ils vérifient aussi que les tailles déclarées sont respectées). Les mesures Windows sont lues dans `berth-shell` (où vit le Win32, ADR 0001) ; les sources dans `apps/berth/src-tauri/src/sources/` ne font que les appeler, calculer et publier. Les deux ne mesurent que lorsqu'une tuile de leur sorte existe (`wanted()`).

**Système** (`kind: "system"`) — mesure toutes les 2 s.

- Données publiées : `{ cpu: number /* 0..100, toutes les cœurs */, cpuHistory: number[] /* 60 dernières mesures = 2 min */, memUsed: number, memTotal: number /* octets */, disks: { root: string /* "C:" */, free: number, total: number }[] /* lecteur système, puis « D: » s'il existe */ }`.
- Sources Windows : `GetSystemTimes` (écart entre deux mesures → %), `GlobalMemoryStatusEx`, `GetDiskFreeSpaceExW` sur le lecteur système (`%SystemDrive%`), puis sur « D: » ; un lecteur absent ou illisible est omis. Fonctionnalité `windows` à ajouter : `Win32_System_SystemInformation`.
- Petite : une ligne par mesure (CPU, RAM, lecteur système, « D: »), chacune avec son pourcentage et une barre fine de 3 px. Large : le pourcentage CPU, sa courbe sur 2 min, « RAM 19,5 / 32 Go », puis l'espace libre de chaque lecteur (« C: 61 Go libres », « D: 800 Go libres »).
- Couleurs : barres en bleu (`--info`) ; un disque plein à 90 % ou plus, ou une RAM à 90 % ou plus, passe en ambre (`--warning`).
- Avant la deuxième mesure, le CPU affiche « … ».

**Réseau** (`kind: "network"`) — mesure chaque seconde.

- Données publiées : `{ link: "wifi" | "wired" | "offline" | "unknown", name: string | null /* nom du réseau */, down: number, up: number /* octets/s */, downHistory: number[], upHistory: number[] /* 60 dernières secondes */ }`.
- Débit : `GetIfTable2`, différence des compteurs d'octets entre deux mesures, **sommée sur les cartes physiques en service seulement** (`InterfaceAndOperStatusFlags.HardwareInterface`, état `IfOperStatusUp`, ni boucle locale ni cartes virtuelles : le vEthernet de WSL ou Hyper-V doublerait le compte). Un compteur qui recule (carte réinitialisée) donne 0 pour cette mesure. Fonctionnalité `windows` à ajouter : `Win32_NetworkManagement_IpHelper` (et `Win32_NetworkManagement_Ndis` si les types l'exigent).
- Lien et nom : la même lecture que `berth-shell::status::network`, plus `ConnectionProfile::ProfileName` pour le nom (Wi-Fi : le nom du réseau ; câble : le nom du profil). Pas de mesure de latence (pas de ping) : la maquette la montrait, elle est retirée.
- Petite : nom du réseau, « ↓ 12,4 » et « ↑ 1,1 », l'unité dessous. Large : nom, deux courbes (descendant en bleu, montant en gris) sur 60 s, puis les deux débits.
- Unités : Ko/s sous 1 Mo/s, Mo/s au-delà, une décimale, virgule française. Hors ligne : « Hors ligne », débits à 0, courbes plates.

Tests : les calculs (pourcentage CPU entre deux mesures, différence de compteurs avec retour à zéro, choix des cartes, format des unités, seuils d'ambre) sont des fonctions pures testées sans Windows ; les composants ont un test de rendu par taille et par état (première mesure, normal, ambre, hors ligne).

## Contraintes

- Le cœur reste pur (pas d'E/S) : les sources vivent dans l'app Tauri, comme `media.rs` et `weather_http.rs`.
- Une fenêtre par tuile (ADR 0001) inchangé.
- Les quatre widgets existants et les réglages enregistrés continuent de fonctionner sans migration.
- Une ADR `0010-open-widget-contract.md` consigne la décision.

## Décisions de l'auteur du design (à vérifier par le propriétaire)

- Sources sur un thread OS dédié, `run` appelé une fois, pas de `stop` ; dernière valeur gardée au retrait.
- Publication d'une donnée de widget sans resynchroniser les fenêtres ; une par seconde au plus par source (et non 4).
- L'identifiant de tuile fait partie des actions dès la première version.
- Option B : seule exigence, le JSON simple à la frontière widget ↔ source.
- Météo et musique ne migrent pas ; guide en anglais.
- Système et Réseau en petite et large seulement ; pas de ping ni de fréquence CPU ; ambre à 90 % ; seules les cartes réseau physiques comptent.
- Une tuile enregistrée dont la sorte est inconnue garde sa place ; les identifiants relus des réglages ne sont pas revalidés.

## Laissé au constructeur

- Le découpage exact du débit de `Publisher` et la façon de suivre les tuiles « voulues ».
- La forme du test qui relie sources Rust et registre TS.
- Le rendu de la tuile « Widget indisponible », dans le style des tuiles existantes.

## Maquettes des nouveaux widgets

Toile « Berth, nouveaux widgets » : https://claude.ai/artifact/UWUo6LEoV2kQKV1yEGdn4F (2026-12-07, à valider par le propriétaire).

- **Système** et **Réseau** : réalisés dans ce design (§ 8), maquettes en petite et large sur la planche « Autres widgets proposés ».
- Les autres idées de la planche restent des propositions : Depuis le démarrage, Horloges du monde, Minuteur, Notes, Agenda du jour, Pull requests.
- La planche « Widget Ledge » est mise de côté (décision du propriétaire, 2026-12-07).

## Suite (hors de ce design)

- Widget Ledge : le propriétaire y réfléchira plus tard. La spec du 2026-12-06 exclut tout lien avec Ledge ; rien ici ne lève cette règle.
- Les autres widgets proposés, chacun sur le contrat.
