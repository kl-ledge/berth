# Berth lot 5 — recherche — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Alt+Espace (ou « Rechercher » dans le menu Berth) ouvre un panneau centré sur l'écran de la souris. On y trouve les applications du menu Démarrer, les pages de Paramètres, les fichiers indexés par Windows, un calcul et une ligne « sur le web ». Entrée ouvre le résultat.

**Architecture:** le patron des lots 1 et 2. `berth-core::search` (pur) porte les entrées, la correspondance et le score, l'assemblage des groupes, les compteurs d'ouverture, le calcul, la liste des réglages et la géométrie du panneau. `berth-shell` porte le Win32 et le WinRT : raccourci global, lecture du dossier Applications et de ses icônes, requête de l'index Windows Search, ouverture d'une cible, presse-papiers. L'application tient un `Search` du cœur derrière son propre verrou, ouvre une fenêtre `search` réutilisée et expose des commandes minces. La vue envoie le texte avec un numéro de requête, reçoit des `Results` typés et ignore toute réponse plus ancienne que sa dernière requête.

**Tech Stack:** celle du lot 2 (Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4). Fonctions du crate `windows` ajoutées : `Storage`, `Storage_Search` (et ce que la tâche 7 trouve nécessaire, à vérifier dans la doc du crate).

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`, section « Recherche (lot 5) ». Voir aussi « Barre du haut » (menu Berth), « Réglages » (page Général), « Surfaces » et « À éviter absolument ». Maquettes : `docs/mockups/berth-proto.dc.html` et `berth-proto-clair.dc.html` (bloc `openSearch`, entrée « Rechercher » du menu Berth). Consignes : `CLAUDE.md`. Plan précédent, pour le format et les interfaces : `docs/superpowers/plans/2026-12-06-berth-lot-2-top-bar-tray.md`.

## Décisions

Le propriétaire a validé d'avance la spec et le plan, puis est parti (message relayé par Nova le 2026-12-06 23:29). Les cinq questions posées (tâche ledge t618b6e) ont été tranchées par le rédacteur, chacune sur sa recommandation. Elles sont consignées dans `.superpowers/sdd/lot-5-ledger.md` et reprises dans la spec.

## Mes choix (points mineurs tranchés par le rédacteur)

- La technique de requête de l'index se décide à la tâche 7 sur une mesure. Première piste : WinRT `Windows.Storage.Search` (`QueryOptions` avec `IndexerOption::OnlyUseIndexer`, profondeur `Deep`, sur le dossier du profil). Si une requête de 5 résultats prend plus de 500 ms au banc, on passe à OLE DB `Search.CollatorDSO` (`SELECT TOP 5 System.ItemPathDisplay … WHERE SCOPE='file:<profil>' AND System.FileName LIKE '%mot%' ORDER BY System.DateModified DESC`). L'interface `search_files` ne change pas.
- Délai de la requête de fichiers : 2 s. Au-delà, le groupe est absent pour cette frappe.
- La vue attend 150 ms de pause dans la frappe avant de demander les fichiers. Les applications et les réglages répondent à chaque frappe.
- Icônes d'applications : PNG de 48 px, réduites à 22 px par la vue. Elles sont servies une fois par identifiant, comme les icônes de la zone de notification (`search_icon`, sur le modèle de `tray_image`).
- Moteur web : `https://www.google.com/search?q=<texte encodé>`.
- Les nombres du calcul s'affichent à la française : virgule décimale, 10 chiffres significatifs au plus, sans séparateur de milliers. Une division par zéro ou un résultat non fini ne donne pas de ligne Calcul.
- Les compteurs d'ouverture sont dans `usage.json`, à côté de `settings.json` (`berth_shell::settings_dir()`), au format `{"version":1,"counts":{"app:…":3}}`. Un fichier illisible repart de zéro, et le journal le dit.
- Réglages au schéma 3 : `searchHotkey` (vrai par défaut). Le lot 3 (dock) monte peut-être aussi le schéma. Au rebase, le lot fusionné en second prend le numéro suivant et ajoute sa marche de migration.

## Global Constraints

- Code, identifiants et commentaires de documentation en anglais. Textes affichés en français, sans vouvoiement : « Rechercher une application, un fichier, un réglage », « Meilleur résultat », « Applications », « Réglages », « Fichiers », « Calcul », « Rechercher « … » sur le web », « Ouvrir la recherche avec Alt+Espace », « Alt+Espace est déjà utilisé par une autre application. »
- Tout `unsafe` et tout appel Win32 ou WinRT vivent dans `crates/berth-shell`. `berth-core` ne dépend ni de `windows` ni de `tauri`.
- Une commande Tauri valide, appelle le cœur ou la coquille, renvoie. Une commande qui peut bloquer (Windows Search, lecture du dossier Applications, `ShellExecuteExW`) tourne sur une tâche bloquante, jamais sous un verrou.
- Un fichier, un rôle. Au-delà d'environ 300 lignes, il se découpe.
- `#![warn(missing_docs)]`, `//!` en tête de module, `///` et TSDoc sur tout symbole public, sections `# Errors`, `# Panics` et `# Safety`. Chaque contrainte de Windows est commentée avec sa source.
- Jamais de `SetWindowRgn`. La barre native reste rendue en toute circonstance (rien dans ce lot ne la touche).
- Panneau, d'après la maquette : 640 px logiques de large, champ de 56 px (marge 0 16, écart 12, loupe de 18 px, texte de 16 px), filet sous le champ `--at-line2`, liste avec une marge de 6, lignes `.mi` de 40 px (écart 12, icône 22), en-têtes de 12 px en encre 2 (marge 6 10 2), rayon 16. Fond, liseré et ombre : ceux des menus de la barre (`0 20px 40px -12px rgba(0,0,0,0.7)`). Haut de la carte à 22 % de la hauteur de la zone de travail, centré horizontalement.
- Plafonds : Applications 5, Réglages 4, Fichiers 5, Calcul 1, Web 1, champ vide 6, 14 lignes au plus.
- Avant tout commit : `tools/check.sh`. Commits en anglais, style conventionnel, terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Pas de push.
- Banc Windows : demander le feu vert à Nova (SendMessage « Nova ») avant de lancer `berth.exe`, le lui dire après. Arrêt : `berth-win stop`, puis `<target>\debug\berth.exe --restore`. Ensuite, vérifier l'état de référence avec `bt mon` et `bt taskbars`. Jamais de touche ni de clic vers une fenêtre du propriétaire. Pour les essais de fichiers, seulement des requêtes en lecture sur des fichiers existants.
- Consulter la documentation à jour du crate `windows` 0.62 et de Microsoft Learn avant chaque API (`RegisterHotKey`, `SHGetKnownFolderItem`, `IShellItemImageFactory`, `Windows.Storage.Search`, `ShellExecuteExW`, `AllowSetForegroundWindow`, presse-papiers).

## Review Focus

1. **Alt+Espace déjà pris** (PowerToys Run, un lanceur) : Berth démarre normalement. Le menu Berth ouvre toujours la recherche, et Réglages › Général affiche la ligne d'avertissement. Test : tâche 6 (`taken_hotkey_is_reported`), tâche 9 (`hotkey_state_follows_the_setting`).
2. **Réponse de fichiers en retard** : une réponse de Windows Search pour « chr » arrive après celle de « chrome ». Elle ne doit ni remplacer la liste ni déplacer la sélection. Tests : tâche 10 (`stale_answer_is_dropped`, `selection_keeps_its_key_when_files_arrive`).
3. **Windows Search arrêté ou lent** : le groupe Fichiers manque, le reste répond, rien ne gèle. Tests : tâche 7 (`files_query_times_out`), tâche 4 (`results_without_files_have_no_file_group`).
4. **Texte bizarre** : vide, espaces seuls, 10 000 caractères, emoji, guillemets ou `%` dans la ligne web, expression invalide (`2+`, `((`), `1/0`. Rien ne casse, la ligne web est bien encodée. Tests : tâche 2 (`calc_rejects_garbage`, `web_url_encodes_everything`), tâche 9 (`query_is_truncated`).
5. **Le panneau perd le focus au profit d'une fenêtre de Berth** (la barre, Réglages) ou sur un autre écran : il se ferme. Le premier plan reste là où l'utilisateur a cliqué, et rouvrir le place sur l'écran de la souris. Test : tâche 9 (`panel_rect_*`) et scénario de banc 4 de la tâche 12.

---

## Structure des fichiers

```
crates/berth-core/src/search/
  mod.rs          types publics : Kind, Entry, Hit, Group, Results, Target ; Search (état pur)
  matching.rs     normalisation, Match, score
  calc.rs         évaluateur, format français, web_url
  pages.rs        la liste des pages de Paramètres (titre, mots-clés, URI)
  assemble.rs     meilleur résultat, groupes, plafonds, champ vide
  usage.rs        compteurs d'ouverture et leur format versionné
  panel.rs        rectangle du panneau sur un écran
crates/berth-core/src/settings/{schema,migrate}.rs   searchHotkey, schéma 3
crates/berth-core/src/snapshot.rs, core/mod.rs        SearchView (état du raccourci)
crates/berth-shell/src/
  hotkey.rs       RegisterHotKey sur un fil à fenêtre de messages
  apps.rs         dossier Applications : nom, identifiant, icône PNG
  files.rs        requête de l'index Windows Search, avec délai
  launch.rs       ouvrir une cible, révéler un fichier, presse-papiers
  image.rs        + HBITMAP → PNG
crates/berth-shell/examples/probe/search.rs           --hotkey, --apps, --files <texte>
apps/berth/src-tauri/src/
  search.rs           état de recherche de l'app (Search, icônes, dernière lecture), usage.json
  search/window.rs    fenêtre `search` : création, place, ouverture, fermeture, focus
  commands/search.rs  open_search, search_query, search_files, search_open, search_close, search_resize, search_icon, set_search_hotkey
apps/berth/src/views/search/
  SearchWindow.tsx, ResultList.tsx, useSearch.ts, search.css, *.test.tsx
apps/berth/src/views/bar/menus/BerthMenu.tsx           entrée « Rechercher »
apps/berth/src/views/settings/pages/General.tsx        interrupteur Alt+Espace
tools/render/search.cjs                                rendu réel du panneau
docs/adr/0009-search-sources.md, docs/recette/lot-5.md
```

---

### Task 1: Correspondance et score

**Files:**
- Create: `crates/berth-core/src/search/mod.rs` (déclarations seulement pour l'instant), `crates/berth-core/src/search/matching.rs`
- Modify: `crates/berth-core/src/lib.rs` (`pub mod search;`)

**Interfaces:**
- Produces:
  - `pub fn normalize(text: &str) -> String` : minuscules, accents retirés (décomposition latine à la main : table des lettres accentuées françaises et courantes, `œ`→`oe`, `æ`→`ae`, `ß`→`ss`), espaces successifs réduits à un, bords retirés. Pas de nouvelle dépendance.
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)] pub enum Match { Exact, Prefix, WordPrefix, Acronym, Keyword, Subsequence }` : l'ordre de déclaration va du meilleur au moins bon.
  - `pub fn best_match(query: &str, title: &str, keywords: &[&str]) -> Option<Match>` : `query` est déjà normalisé et non vide ; `title` et `keywords` sont normalisés à l'intérieur. Une requête de plusieurs mots correspond quand chaque mot correspond, au moins en `WordPrefix`. Le résultat est le moins bon des mots. `Keyword` : un mot-clé commence par le mot.

- [ ] **Step 1: Write the failing tests** in `matching.rs`:

```rust
#[test] fn normalize_strips_case_accents_and_spaces() {
    assert_eq!(normalize("  Écran   et Œuvre "), "ecran et oeuvre");
}
#[test] fn match_order() {
    assert_eq!(best_match("chrome", "Google Chrome", &[]), Some(Match::WordPrefix));
    assert_eq!(best_match("google chrome", "Google Chrome", &[]), Some(Match::Exact));
    assert_eq!(best_match("goo", "Google Chrome", &[]), Some(Match::Prefix));
    assert_eq!(best_match("vsc", "Visual Studio Code", &[]), Some(Match::Acronym));
    assert_eq!(best_match("vscd", "Visual Studio Code", &[]), Some(Match::Subsequence));
    assert_eq!(best_match("wifi", "Réseau et Internet", &["wi-fi", "wifi"]), Some(Match::Keyword));
    assert_eq!(best_match("zzz", "Google Chrome", &[]), None);
    assert!(Match::Exact < Match::Keyword);
}
#[test] fn every_word_must_match() {
    assert_eq!(best_match("studio code", "Visual Studio Code", &[]), Some(Match::WordPrefix));
    assert_eq!(best_match("studio zzz", "Visual Studio Code", &[]), None);
}
#[test] fn accents_in_query_and_title_are_ignored() {
    assert_eq!(best_match("parametres", "Paramètres", &[]), Some(Match::Exact));
}
```

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core search::matching`. Expected: FAIL (module absent).
- [ ] **Step 3: Implement** `normalize` and `best_match` in `matching.rs`.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(search): normalize text and rank a match`.

### Task 2: Calcul et ligne web

**Files:**
- Create: `crates/berth-core/src/search/calc.rs`

**Interfaces:**
- Produces:
  - `pub fn evaluate(text: &str) -> Option<f64>` : descente récursive sur `+ - * / ^ %`, les signes `×`, `÷` et `−`, les parenthèses et le moins unaire. Les nombres prennent une virgule ou un point décimal. `%` est le modulo. `^` est associatif à droite et passe avant le moins unaire (`-2^2` = −4). Renvoie `None` sans opérateur binaire (un nombre seul n'est pas un calcul), pour une syntaxe invalide, un résultat non fini, ou plus de 200 caractères.
  - `pub fn format_number(value: f64) -> String` : 10 chiffres significatifs au plus, zéros de fin retirés, virgule décimale, `-0` affiché `0`. Au-delà de 1e15 ou en dessous de 1e-6 (hors 0), notation `1,5e20`.
  - `pub fn web_url(query: &str) -> String` : `https://www.google.com/search?q=` + encodage pour cent de l'UTF-8. Seuls `A–Z a–z 0–9 - _ . ~` passent tels quels, et l'espace devient `+`.

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn calc_basic() {
    assert_eq!(evaluate("12*7"), Some(84.0));
    assert_eq!(evaluate("1,5 + 2"), Some(3.5));
    assert_eq!(evaluate("(1+2)×3"), Some(9.0));
    assert_eq!(evaluate("2^3^2"), Some(512.0));
    assert_eq!(evaluate("-2^2"), Some(-4.0));
    assert_eq!(evaluate("10 % 4"), Some(2.0));
    assert_eq!(evaluate("7 ÷ 2"), Some(3.5));
}
#[test] fn calc_rejects_garbage() {
    for t in ["", "42", "2+", "((", "1/0", "abc", "2++", "chrome", &"1+".repeat(150)] {
        assert_eq!(evaluate(t), None, "{t}");
    }
}
#[test] fn numbers_print_the_french_way() {
    assert_eq!(format_number(84.0), "84");
    assert_eq!(format_number(3.5), "3,5");
    assert_eq!(format_number(1.0 / 3.0), "0,3333333333");
    assert_eq!(format_number(-0.0), "0");
    assert_eq!(format_number(1.5e20), "1,5e20");
}
#[test] fn web_url_encodes_everything() {
    assert_eq!(web_url("météo paris"), "https://www.google.com/search?q=m%C3%A9t%C3%A9o+paris");
    assert_eq!(web_url("a&b=c%\"#"), "https://www.google.com/search?q=a%26b%3Dc%25%22%23");
}
```

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core search::calc`. Expected: FAIL.
- [ ] **Step 3: Implement** the three functions.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(search): calculator and web search address`.

### Task 3: Pages de Paramètres

**Files:**
- Create: `crates/berth-core/src/search/pages.rs`

**Interfaces:**
- Produces: `pub struct SettingsPageEntry { pub title: &'static str, pub keywords: &'static [&'static str], pub uri: &'static str }` and `pub const SETTINGS_PAGES: &[SettingsPageEntry]`.

Contenu : entre 50 et 70 pages, avec les titres français de Windows 11. Les URI viennent de la liste Microsoft Learn « Launch the Windows Settings app » (`ms-settings:` ; https://learn.microsoft.com/windows/apps/develop/launch/launch-settings-app), à citer en tête du fichier. La liste doit au moins couvrir : Affichage (`ms-settings:display`), Son (`sound`), Notifications, Alimentation (`powersleep`), Stockage, Multitâche, Bluetooth et appareils, Imprimantes, Souris, Wi-Fi (`network-wifi`), Ethernet, VPN, Réseau et Internet (`network-status`), Arrière-plan, Couleurs, Thèmes, Écran de verrouillage, Applications installées (`appsfeatures`), Applications par défaut, Applications au démarrage (`startupapps`), Comptes, Options de connexion, Date et heure, Langue et région, Clavier, Jeux, Accessibilité (taille du texte, contraste, loupe), Confidentialité (emplacement, caméra, micro), Windows Update (`windowsupdate`), Sécurité Windows (`windowsdefender`), Informations système (`about`), Récupération, Presse-papiers, Projection, Mode Avion, Mode sombre (vers Couleurs), Veilleuse (`nightlight`). Mots-clés en minuscules, pour les synonymes courants (« wifi », « écran », « résolution », « volume », « mise à jour », « batterie », « fond d'écran », « souris », « imprimante », « heure »).

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn pages_are_well_formed() {
    assert!((50..=70).contains(&SETTINGS_PAGES.len()));
    let mut uris = std::collections::HashSet::new();
    for p in SETTINGS_PAGES {
        assert!(p.uri.starts_with("ms-settings:"), "{}", p.uri);
        assert!(uris.insert(p.uri), "duplicate {}", p.uri);
        assert!(!p.title.is_empty());
        assert!(p.keywords.iter().all(|k| *k == k.to_lowercase()));
    }
}
#[test] fn common_words_find_their_page() {
    use super::matching::{best_match, normalize};
    let find = |q: &str| SETTINGS_PAGES.iter().find(|p| best_match(&normalize(q), p.title, p.keywords).is_some()).map(|p| p.uri);
    assert_eq!(find("wifi"), Some("ms-settings:network-wifi"));
    assert_eq!(find("son"), Some("ms-settings:sound"));
    assert_eq!(find("mise à jour"), Some("ms-settings:windowsupdate"));
}
```

(`find` prend la première page qui correspond : l'ordre de la table doit mettre ces pages avant celles qui partagent ces mots.)

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core search::pages`. Expected: FAIL.
- [ ] **Step 3: Write** the table.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(search): French list of Windows settings pages`.

### Task 4: Assemblage des résultats et compteurs

**Files:**
- Create: `crates/berth-core/src/search/assemble.rs`, `crates/berth-core/src/search/usage.rs`
- Modify: `crates/berth-core/src/search/mod.rs` (types publics et `Search`)

**Interfaces:**
- Consumes: `best_match`, `normalize`, `Match` (tâche 1) ; `evaluate`, `format_number`, `web_url` (tâche 2) ; `SETTINGS_PAGES` (tâche 3).
- Produces (dans `search/mod.rs`, tous `Serialize`, `rename_all = "camelCase"` ; les enums en `camelCase`) :

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Kind { App, Setting, File, Calc, Web }   // Ord = group order
pub struct AppEntry { pub id: String, pub name: String, pub icon_id: Option<String> }   // id = parsing name du dossier Applications
pub struct FileEntry { pub path: String, pub name: String, pub folder: String }
pub struct Hit { pub key: String, pub kind: Kind, pub title: String, pub subtitle: Option<String>, pub icon_id: Option<String> }
pub struct Group { pub kind: Kind, pub hits: Vec<Hit> }
pub struct Results { pub query_id: u64, pub top: Option<Hit>, pub groups: Vec<Group> }
pub enum Target { App(String), Uri(String), File(String), Reveal(String), Copy(String) }
pub struct Search { /* apps: Vec<AppEntry>, usage: Usage, last_files: Vec<FileEntry> */ }
impl Search {
    pub fn new(usage: Usage) -> Search;
    pub fn set_apps(&mut self, apps: Vec<AppEntry>);          // drops "Désinstaller…"/"Uninstall…" (après normalize, préfixes "desinstaller", "uninstall")
    pub fn apps(&self) -> &[AppEntry];
    pub fn query(&self, query_id: u64, text: &str) -> Results;                         // sans fichiers
    pub fn with_files(&mut self, query_id: u64, text: &str, files: Vec<FileEntry>) -> Results; // retient last_files
    pub fn target(&self, key: &str, reveal: bool) -> Option<Target>;                 // None : clé inconnue ou fichier hors last_files
    pub fn opened(&mut self, key: &str);                                              // compte app: et setting: seulement
    pub fn usage(&self) -> &Usage;
}
```

Clés : `app:<id>`, `setting:<uri>`, `file:<path>`, `calc:<texte normalisé>`, `web:<texte>`. `target` : `app:` donne `App(id)` ; `setting:` donne `Uri(uri)` si l'URI figure dans `SETTINGS_PAGES` ; `file:` donne `File(path)`, ou `Reveal(path)` avec `reveal`, si le chemin est dans `last_files` ; `calc:` réévalue le texte et donne `Copy(format_number(v))` ; `web:` donne `Uri(web_url(texte))`. Le sous-titre d'un réglage est « Réglages », celui d'un fichier son dossier, celui du calcul le texte tapé. Le titre du calcul est `= 84`, celui du web `Rechercher « <texte> » sur le web`.

Usage (`usage.rs`) : `pub struct Usage { pub version: u32, pub counts: BTreeMap<String, u32> }`, `pub const USAGE_VERSION: u32 = 1`, `Usage::from_json(&str) -> Usage` (illisible ou d'une autre version : vide), `Usage::to_json(&self) -> String`, `count(&self, key) -> u32`, `record(&mut self, key)` (saturé à `u32::MAX`).

Classement dans un groupe : d'abord `Match`, puis le compteur décroissant, puis le titre (ordre alphabétique normalisé). Meilleur résultat : le calcul s'il existe, sinon la meilleure application ou le meilleur réglage selon la même règle (à égalité, l'application passe devant). Il est retiré de son groupe. Ordre des groupes : Applications, Réglages, Fichiers, Calcul, Web. Un groupe vide est omis. Texte vide après normalisation : un seul groupe Applications, les six plus comptées, complétées par ordre alphabétique, et pas de meilleur résultat. Texte de plus de 200 caractères : tronqué à 200 avant tout.

- [ ] **Step 1: Write the failing tests** (`assemble.rs`, avec un `fn search()` de test qui pose les applications « Google Chrome », « Calculatrice », « Visual Studio Code », « Discord », « Désinstaller Foo », « Spotify », « Steam », « Terminal ») :

```rust
#[test] fn top_hit_is_removed_from_its_group() {
    let r = search().query(1, "chr");
    assert_eq!(r.top.as_ref().unwrap().title, "Google Chrome");
    assert!(r.groups.iter().all(|g| g.hits.iter().all(|h| h.title != "Google Chrome")));
}
#[test] fn uninstallers_are_dropped() { assert!(search().apps().iter().all(|a| a.name != "Désinstaller Foo")); }
#[test] fn calc_is_top_and_web_is_last() {
    let r = search().query(2, "12*7");
    assert_eq!(r.top.as_ref().unwrap().kind, Kind::Calc);
    assert_eq!(r.top.as_ref().unwrap().title, "= 84");
    assert_eq!(r.groups.last().unwrap().kind, Kind::Web);
}
#[test] fn usage_breaks_ties_but_never_beats_a_better_match() {
    let mut s = search();
    for _ in 0..50 { s.opened("app:steam"); }
    let r = s.query(3, "s");   // Spotify et Steam : Prefix tous les deux
    assert_eq!(r.top.unwrap().title, "Steam");
    let r = s.query(4, "spotify"); // Exact bat Steam
    assert_eq!(r.top.unwrap().title, "Spotify");
}
#[test] fn empty_query_lists_six_apps_most_opened_first() {
    let mut s = search();
    s.opened("app:discord");
    let r = s.query(5, "   ");
    assert!(r.top.is_none());
    assert_eq!(r.groups.len(), 1);
    assert_eq!(r.groups[0].hits.len(), 6);
    assert_eq!(r.groups[0].hits[0].title, "Discord");
    assert_eq!(r.groups[0].hits[1].title, "Calculatrice");
}
#[test] fn caps_and_group_order() {
    let r = search().query(6, "e");
    let kinds: Vec<_> = r.groups.iter().map(|g| g.kind).collect();
    assert!(kinds.windows(2).all(|w| w[0] < w[1]));  // Kind derives Ord in declaration order
    assert!(r.groups.iter().all(|g| match g.kind { Kind::App => g.hits.len() <= 5, Kind::Setting => g.hits.len() <= 4, _ => g.hits.len() <= 5 }));
}
#[test] fn results_without_files_have_no_file_group() {
    assert!(search().query(7, "chrome").groups.iter().all(|g| g.kind != Kind::File));
}
#[test] fn files_never_take_the_top_hit_and_unknown_files_have_no_target() {
    let mut s = search();
    let f = FileEntry { path: r"C:\Users\u\Documents\chrome.txt".into(), name: "chrome.txt".into(), folder: r"C:\Users\u\Documents".into() };
    let r = s.with_files(8, "chrome", vec![f]);
    assert_eq!(r.top.unwrap().kind, Kind::App);
    assert!(matches!(s.target(r"file:C:\Users\u\Documents\chrome.txt", true), Some(Target::Reveal(_))));
    assert!(s.target(r"file:C:\Windows\System32\cmd.exe", false).is_none());
    assert!(s.target("setting:ms-settings:../../evil", false).is_none());
}
#[test] fn query_is_truncated() { let long = "a".repeat(10_000); let _ = search().query(9, &long); }
#[test] fn opening_counts_apps_and_settings_only() {
    let mut s = search();
    s.opened("app:steam"); s.opened("setting:ms-settings:sound"); s.opened("web:x"); s.opened("file:C:\\a");
    assert_eq!(s.usage().counts.len(), 2);
}
```

Dans `usage.rs` : `usage_round_trips`, `unreadable_usage_is_empty` (`"{"` et `{"version":9,"counts":{}}` donnent un `Usage` vide en version 1).

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core search`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, `Search`, `assemble` and `Usage`.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(search): assemble grouped results and count openings`.

### Task 5: Réglage du raccourci, géométrie du panneau, instantané

**Files:**
- Create: `crates/berth-core/src/search/panel.rs`
- Modify: `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION = 3` et son test), `settings/schema.rs`, `settings/migrate.rs`, `snapshot.rs`, `core/mod.rs` (champ et méthodes), `crates/berth-core/tests/fixtures/snapshot.json`, `packages/widgets/src/snapshot.ts`, `apps/berth/src/lib/snapshot.ts` (s'il réexporte), le test de fixture

**Interfaces:**
- Produces:
  - `Settings.search_hotkey: bool` (défaut `true`, JSON `searchHotkey`) ; `SettingsView.search_hotkey`.
  - `#[serde(rename_all = "camelCase")] pub enum HotkeyState { Active, Taken, Off }` dans `snapshot.rs` ; `Snapshot.search: SearchView { hotkey: HotkeyState }`.
  - `Core::set_search_hotkey(&mut self, on: bool)`, `Core::set_hotkey_state(&mut self, state: HotkeyState)`, `Core::settings().search_hotkey`. État initial : `Off`.
  - `pub fn panel_rect(work: Rect, scale: f64, card_height: f64) -> Rect` (dans `search/panel.rs`) : rectangle physique de la fenêtre. Largeur `round(PANEL_WIDTH × scale)` avec `pub const PANEL_WIDTH: f64 = 640.0 + 2.0 * PANEL_MARGIN` et `pub const PANEL_MARGIN: f64 = 24.0` (marge d'ombre autour de la carte). Hauteur `round((card_height + 2 × PANEL_MARGIN) × scale)`. Centré horizontalement dans `work`. Le haut de la carte à `work.y + round(0.22 × work.h)`, donc la fenêtre à cette valeur moins `round(PANEL_MARGIN × scale)`. Si la fenêtre dépasse le bas de `work`, elle remonte ; si elle reste plus haute que `work`, elle prend `y = work.y` et `h = work.h`.

- [ ] **Step 1: Write the failing tests:**

```rust
// migrate.rs
#[test] fn v2_document_migrates_with_search_hotkey_on() {
    let s = migrate(serde_json::json!({"version":2,"barPct":110}), 2).unwrap();
    assert_eq!((s.version, s.bar_pct, s.search_hotkey), (3, 110, true));
}
// panel.rs
#[test] fn panel_rect_on_the_125_primary() {
    let work = Rect { x: 0, y: 0, w: 3840, h: 2100 };
    let r = panel_rect(work, 1.25, 300.0);
    assert_eq!(r.w, 860);                       // (640 + 48) × 1.25
    assert_eq!(r.x, (3840 - 860) / 2);
    assert_eq!(r.y, 462 - 30);                  // 0.22 × 2100 = 462, marge 24 × 1.25 = 30
    assert_eq!(r.h, 435);                       // (300 + 48) × 1.25
}
#[test] fn panel_rect_on_the_portrait_150() {
    let work = Rect { x: -2160, y: 0, w: 2160, h: 3768 };
    let r = panel_rect(work, 1.5, 56.0);
    assert_eq!(r.x, -2160 + (2160 - 1032) / 2);
}
#[test] fn panel_rect_stays_inside_a_short_work_area() {
    let work = Rect { x: 0, y: 0, w: 1000, h: 600 };
    let r = panel_rect(work, 1.0, 900.0);
    assert_eq!((r.y, r.h), (0, 600));
    let r = panel_rect(work, 1.0, 500.0);  // 548 high from y 108: moved up to end at 600
    assert_eq!(r.y + r.h, 600);
}
// core tests
#[test] fn search_hotkey_setting_and_state_reach_the_snapshot() {
    let mut core = test_core();
    core.set_search_hotkey(false);
    core.set_hotkey_state(HotkeyState::Taken);
    let snap = core.snapshot();
    assert!(!snap.settings.search_hotkey);
    assert_eq!(snap.search.hotkey, HotkeyState::Taken);
}
```

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core`. Expected: FAIL.
- [ ] **Step 3: Implement.** Mettre à jour la fixture `snapshot.json` et les miroirs TypeScript (`searchHotkey`, `search: { hotkey }`).
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth-core` and `pnpm -r test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(settings): search hotkey setting, schema 3, panel geometry`.

### Task 6: Raccourci global (berth-shell)

**Files:**
- Create: `crates/berth-shell/src/hotkey.rs`, `crates/berth-shell/examples/probe/search.rs`
- Modify: `crates/berth-shell/src/lib.rs`, `crates/berth-shell/examples/probe/main.rs` (`--hotkey`)

**Interfaces:**
- Produces:

```rust
pub enum HotkeyError { Taken, Failed(String) }        // Taken : ERROR_HOTKEY_ALREADY_REGISTERED
pub struct Hotkey { /* fil + fenêtre de messages */ }
impl Hotkey {
    /// Registers Alt+Space (MOD_ALT | MOD_NOREPEAT, VK_SPACE) on its own thread and calls
    /// `on_press` on that thread at each press. Dropping it unregisters and ends the thread.
    pub fn alt_space(on_press: impl Fn() + Send + 'static) -> Result<Hotkey, HotkeyError>;
}
```

Même patron que `events.rs` : un fil, une fenêtre `HWND_MESSAGE`, `RegisterHotKey` sur ce fil (un raccourci appartient au fil qui l'a enregistré), une boucle `GetMessageW` et `WM_HOTKEY`. La réponse de l'enregistrement revient par un canal avant que `alt_space` rende la main. `Drop` poste `WM_CLOSE`, puis `UnregisterHotKey` et `DestroyWindow` s'exécutent sur le fil, qu'on attend. Source : https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerhotkey.

- [ ] **Step 1: Write the failing test** (`#[cfg(test)]` dans `hotkey.rs`, Windows seulement) :

```rust
#[test] fn taken_hotkey_is_reported() {
    let first = Hotkey::alt_space(|| {});
    // Either Berth's first registration succeeded and a second one is refused as taken,
    // or another application already holds Alt+Space on this machine.
    let second = Hotkey::alt_space(|| {});
    assert!(matches!(second, Err(HotkeyError::Taken)));
    drop(first);
}
#[test] fn dropping_frees_the_hotkey() {
    if let Ok(h) = Hotkey::alt_space(|| {}) { drop(h); assert!(Hotkey::alt_space(|| {}).is_ok()); }
}
```

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell hotkey`. Expected: FAIL.
- [ ] **Step 3: Implement** `hotkey.rs` and the probe `--hotkey` (print `pressed` at each Alt+Space for 20 s, or `taken`).
- [ ] **Step 4: Run** the tests. Expected: PASS. Banc (après le feu vert de Nova, puisque la souris et le clavier bougent) : lancer la sonde `--hotkey`, envoyer `bt key 12 20` (Alt, Espace) avec la sonde au premier plan, et vérifier `pressed`. Noter si Alt+Espace est déjà pris sur la machine.
- [ ] **Step 5: Commit** `feat(shell): global Alt+Space hotkey`.

### Task 7: Applications, fichiers, ouverture (berth-shell)

**Files:**
- Create: `crates/berth-shell/src/apps.rs`, `crates/berth-shell/src/files.rs`, `crates/berth-shell/src/launch.rs`
- Modify: `crates/berth-shell/src/image.rs` (HBITMAP → PNG), `lib.rs`, `Cargo.toml` (fonctions du crate `windows`), `examples/probe/search.rs` (`--apps`, `--files <texte>`)

**Interfaces:**
- Produces:

```rust
pub struct InstalledApp { pub id: String, pub name: String, pub png: Option<Vec<u8>> }
/// Lists the Applications folder (FOLDERID_AppsFolder) as the Start menu shows it, with a
/// 48 px icon each. Blocks for up to a few seconds; call it off the main thread.
/// # Errors  When COM or the folder cannot be read.
pub fn installed_apps() -> std::io::Result<Vec<InstalledApp>>;

pub struct FoundFile { pub path: String, pub name: String, pub folder: String }
/// Files of the user's profile whose name contains every word, from the Windows Search index
/// only, most recently modified first, at most `limit`, giving up after `timeout`.
/// # Errors  `TimedOut` past the timeout; another error when the index cannot be queried.
pub fn find_files(words: &[String], limit: usize, timeout: Duration) -> std::io::Result<Vec<FoundFile>>;

pub enum Launch { App(String), Uri(String), File(String), Reveal(String) }
/// Opens a target as the shell would, allowing the started process to take the foreground.
pub fn launch(target: &Launch) -> std::io::Result<()>;
/// Puts `text` on the clipboard as Unicode text.
pub fn set_clipboard_text(text: &str) -> std::io::Result<()>;
```

Comment :
- `installed_apps` : sur un fil COM STA à lui, `SHGetKnownFolderItem(FOLDERID_AppsFolder)`, `BindToHandler(BHID_EnumItems)` puis `IEnumShellItems`. Le nom vient de `SIGDN_NORMALDISPLAY`, l'id de `SIGDN_PARSINGNAME` (un AUMID ou un chemin). L'icône vient de `IShellItemImageFactory::GetImage(48×48, SIIGBF_ICONONLY)`, convertie en PNG par `image.rs`. Une icône illisible donne `png: None`, sans faire échouer la lecture.
- `find_files` : technique choisie à la mesure (voir « Mes choix »). Les mots arrivent déjà normalisés. Un mot contenant `'`, `"`, `%`, `_`, `*` ou `\` est échappé, ou bien le mot est écarté, selon ce que la technique permet ; le cas est commenté. Le délai se tient par un fil et `recv_timeout`. Un fil en retard termine sa requête seul, puis s'arrête.
- `launch` : `AllowSetForegroundWindow(ASFW_ANY)`, puis `ShellExecuteExW` avec `SEE_MASK_NOASYNC`. `App(id)` ouvre `shell:AppsFolder\<id>`. `Reveal(path)` lance `explorer.exe /select,"<path>"`.
- `set_clipboard_text` : `OpenClipboard`, `EmptyClipboard`, `SetClipboardData(CF_UNICODETEXT)` avec une mémoire `GlobalAlloc(GMEM_MOVEABLE)`, puis `CloseClipboard`, en réessayant 5 fois à 20 ms si le presse-papiers est tenu.

- [ ] **Step 1: Write the failing tests** (Windows) :

```rust
// apps.rs
#[test] fn installed_apps_include_explorer() {
    let apps = installed_apps().unwrap();
    assert!(apps.len() > 10);
    assert!(apps.iter().any(|a| a.id.to_lowercase().contains("explorer")) || apps.iter().any(|a| a.name.contains("Explorateur")));
    assert!(apps.iter().filter(|a| a.png.is_some()).count() * 2 > apps.len());
}
// files.rs
#[test] fn files_query_times_out() {
    let r = find_files(&["berth".into()], 5, Duration::from_millis(1));
    assert!(r.is_err() || r.unwrap().len() <= 5);
}
#[test] fn quotes_in_words_do_not_break_the_query() {
    assert!(find_files(&["l'été".into(), "100%".into()], 5, Duration::from_secs(5)).is_ok());
}
// launch.rs
#[test] fn clipboard_round_trip() { set_clipboard_text("berth 84").unwrap(); /* read back with GetClipboardData */ }
```

(Le presse-papiers du propriétaire est écrasé par ce test. Le lancer une fois au banc et le noter dans la recette ; sinon, le marquer `#[ignore]` avec la raison, puis le lancer à la main.)

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell -- apps files launch`. Expected: FAIL.
- [ ] **Step 3: Implement**, then the probes `--apps` (compte, 10 premiers noms, durée, PNG écrits dans `%TEMP%\berth-trial\test\apps\`) and `--files <texte>` (résultats et durée de 5 requêtes).
- [ ] **Step 4: Run** the tests, then the probes on Windows (aucune fenêtre ne s'ouvre, pas besoin du banc partagé). Expected: PASS. Noter dans le registre les durées : lecture des applications, et requête de fichiers (médiane sur 5). Si la médiane dépasse 500 ms, passer à OLE DB et mesurer de nouveau.
- [ ] **Step 5: Commit** `feat(shell): installed apps, indexed files, launch and clipboard`.

### Task 8: ADR des sources de la recherche

**Files:**
- Create: `docs/adr/0009-search-sources.md`

Contexte (la barre native masquée emporte Démarrer et sa loupe), décision (dossier Applications, index Windows Search avec la technique retenue et ses mesures de la tâche 7, liste de réglages dans le cœur, aucun index à Berth, Alt+Espace par `RegisterHotKey`, sans crochet clavier), conséquences (sans Windows Search, pas de fichiers ; Alt+Espace peut être pris ; la touche Windows ouvre toujours Démarrer).

- [ ] **Step 1: Write** the ADR with the measured numbers.
- [ ] **Step 2: Commit** `docs(adr): search sources and hotkey`.

### Task 9: Branchement dans l'application

**Files:**
- Create: `apps/berth/src-tauri/src/search.rs`, `apps/berth/src-tauri/src/search/window.rs`, `apps/berth/src-tauri/src/commands/search.rs`, `apps/berth/src-tauri/capabilities/search.json`
- Modify: `main.rs` (modules, commandes), `app.rs` (création de l'état et de la fenêtre au démarrage, raccourci selon le réglage), `commands/mod.rs`, `build.rs` (noms des commandes), `capabilities/default.json` (`allow-open-search`, `allow-set-search-hotkey`, et `search` dans `windows`)

**Interfaces:**
- Consumes: `Search`, `Results`, `Target`, `Usage`, `panel_rect`, `HotkeyState` (tâches 4 et 5) ; `Hotkey`, `installed_apps`, `find_files`, `launch`, `set_clipboard_text` (tâches 6 et 7) ; `png_id`, `png_data_url` (`png.rs`) ; `app::intent`, `berth_shell::{cursor_position, monitors, foreground_window, give_foreground, is_own_window}`.
- Produces — commands (all `async`):

| Commande | Arguments | Effet | Renvoie |
|---|---|---|---|
| `open_search` | — | ouvre le panneau, ou le ferme s'il est ouvert | — |
| `search_query` | `queryId: u64, text: String` | `Search::query` | `Results` |
| `search_files` | `queryId: u64, text: String` | `find_files` sur une tâche bloquante (5, 2 s), puis `Search::with_files` ; une erreur donne `query` sans fichiers et une ligne de journal | `Results` |
| `search_open` | `key: String, reveal: bool` | `Search::target`, puis `launch` ou `set_clipboard_text`, puis `opened`, l'écriture de `usage.json` et la fermeture du panneau sans rendre le premier plan | `Result<(), SearchRefusal>` (`unknownResult`, `failed`) |
| `search_close` | — | ferme et rend le premier plan à la fenêtre d'avant | — |
| `search_resize` | `height: f64` (hauteur logique de la carte, bornée à 56..=800) | replace la fenêtre avec `panel_rect` sur l'écran où elle s'est ouverte | — |
| `search_icon` | `id: String` | — | `Option<String>` (data URL) |
| `set_search_hotkey` | `on: bool` | `app::intent`, puis enregistrer ou libérer le raccourci et publier l'état | — |

- Événement `berth://search-open` (sans charge) vers la fenêtre `search` à chaque ouverture : la vue vide son champ, demande `search_query(id, "")` et prend le focus.

Comportement :
- Démarrage : créer `SearchState` (apps vides, `Usage::from_json` lu dans `settings_dir()/usage.json`) et la fenêtre `search` cachée (transparente, sans décorations ni ombre, toujours au-dessus, hors barre des tâches, non redimensionnable, comme `menu`). Lancer `installed_apps` sur un fil, et ranger les icônes par `png_id`. Si `search_hotkey` est vrai, enregistrer `Hotkey::alt_space`, dont la pression poste `window::toggle` sur le fil principal. Publier `Active`, `Taken` (et journaliser) ou `Off`.
- `window::toggle` / ouverture : retenir le premier plan s'il n'est pas à Berth, retenir l'écran sous la souris (`cursor_position`, `monitors`, sinon le principal), placer avec la dernière hauteur connue (56 au début), émettre `berth://search-open`, montrer, donner le focus. Si la dernière lecture des applications date de plus de 60 s, la relancer sur un fil.
- Perte du focus : cacher, sans rendre le premier plan (même patron que `menu.rs`).
- `search_close` : cacher, puis rendre le premier plan à la fenêtre retenue, avec `give_foreground` avant de cacher (voir sa doc).
- Verrous : `SearchState` a son propre `Mutex`, jamais tenu pendant `find_files`, `installed_apps`, `launch` ni un appel au fil principal.

- [ ] **Step 1: Write the failing tests** (`search.rs`, pur côté app) :

```rust
#[test] fn hotkey_state_follows_the_setting() {
    assert_eq!(hotkey_state(false, None), HotkeyState::Off);
    assert_eq!(hotkey_state(true, Some(Ok(()))), HotkeyState::Active);
    assert_eq!(hotkey_state(true, Some(Err(HotkeyErrorKind::Taken))), HotkeyState::Taken);
}
#[test] fn apps_are_rescanned_after_sixty_seconds() {
    assert!(needs_rescan(None, Instant::now()));
    let t = Instant::now();
    assert!(!needs_rescan(Some(t), t + Duration::from_secs(59)));
    assert!(needs_rescan(Some(t), t + Duration::from_secs(61)));
}
#[test] fn query_is_truncated() { assert_eq!(clip_query(&"é".repeat(500)).chars().count(), 200); }
```

(`hotkey_state(on: bool, registered: Option<Result<(), HotkeyErrorKind>>) -> HotkeyState`, `needs_rescan(last: Option<Instant>, now: Instant) -> bool`, `clip_query(&str) -> String` : petites fonctions pures du module, pour que les commandes restent minces.)

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth`. Expected: FAIL.
- [ ] **Step 3: Implement** the module, the window and the commands. Compile: `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(search): app state, window and commands`.

### Task 10: La vue de recherche

**Files:**
- Create: `apps/berth/src/views/search/SearchWindow.tsx`, `ResultList.tsx`, `useSearch.ts`, `search.css`, `SearchWindow.test.tsx`, `useSearch.test.tsx`, `tools/render/search.cjs`
- Modify: `apps/berth/src/App.tsx` (`view=search`), `apps/berth/src/lib/ipc.ts` (types `Kind`, `Hit`, `Group`, `Results`, `SearchRefusal`, intentions `openSearch`, `searchQuery`, `searchFiles`, `searchOpen`, `searchClose`, `searchResize`, `searchIcon`, `setSearchHotkey`), `apps/berth/src-tauri/src/search/window.rs` (URL `index.html?view=search`)

**Interfaces:**
- Consumes: les commandes et l'événement de la tâche 9.
- Produces: `useSearch(): { text, setText, results, selected, move(delta: 1 | -1), openSelected(reveal: boolean), close() }`.
  - Chaque frappe : `queryId` incrémenté, `searchQuery`, puis après 150 ms sans frappe `searchFiles` avec le même id. Une réponse dont `queryId` n'est pas le dernier est ignorée.
  - La sélection est une clé. À chaque frappe, elle revient sur la première ligne (le meilleur résultat, sinon la première du premier groupe). Quand les fichiers arrivent pour la même requête, elle garde sa clé si celle-ci est encore là.
  - ↑ et ↓ s'arrêtent aux bords. Entrée lance `searchOpen(key, false)`, Ctrl+Entrée `searchOpen(key, true)` sur un fichier (sur un autre type, comme Entrée). Échap lance `searchClose()`.

Vue : la maquette (voir Global Constraints). `role="combobox"` sur le champ, avec `aria-expanded`, `aria-controls` vers la liste et `aria-activedescendant` vers la ligne choisie. `role="listbox"` sur la liste, `role="option"` et `aria-selected` sur chaque ligne, et un `role="group"` étiqueté par l'en-tête pour chaque groupe. La loupe est décorative (`aria-hidden`). Une icône manquante laisse une case vide de 22 px, et `searchIcon` est demandé une fois par id. La surface suit `settings.surface`, avec les mêmes classes que les menus de la barre. Après chaque rendu, la hauteur de la carte est envoyée par `searchResize` (`ResizeObserver`). Le champ prend le focus à `berth://search-open`. `prefers-reduced-motion` : aucune transition. Un clic sur une ligne l'ouvre.

- [ ] **Step 1: Write the failing tests:**

```tsx
test("typing asks for results, then for files after 150 ms", ...)        // fake timers; searchQuery(1,"c"), searchQuery(2,"ch"), then searchFiles(2,"ch") only
test("stale_answer_is_dropped", ...)                                       // answer of id 1 resolved after id 2: list shows id 2
test("selection_keeps_its_key_when_files_arrive", ...)                     // ↓ to 2nd row, files answer for same id: same row selected
test("arrows stop at the edges and Enter opens the selected key", ...)     // searchOpen("app:…", false)
test("Ctrl+Enter reveals a file", ...)                                      // searchOpen("file:…", true)
test("Escape closes", ...)                                                  // searchClose called
test("combobox points at the active option", ...)                           // aria-activedescendant === id of aria-selected option
test("groups are labelled and the top hit is first", ...)                  // "Meilleur résultat", "Applications", "Réglages"
test("search-open clears the field and asks for the empty list", ...)
```

- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- search`. Expected: FAIL.
- [ ] **Step 3: Implement** the hook, the views and the styles, then `tools/render/search.cjs`, modelled on `bar.cjs`. It renders: an empty field (six applications), « chr » (meilleur résultat, applications, web), « wifi » (réglages), « 12*7 » (calcul), « rapport » (fichiers), in dark and light, at device scale 2.
- [ ] **Step 4: Run** the tests (PASS), `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, then `pnpm --filter @berth/app build && node tools/render/search.cjs /tmp/claude-1000/s/738011111075/scratchpad/search-shots dark` and the same in light. Look at every image beside the mockup (sizes, ink, spacing) and fix any gap.
- [ ] **Step 5: Commit** `feat(search): search panel view`.

### Task 11: Menu Berth et page Général

**Files:**
- Modify: `apps/berth/src/views/bar/menus/BerthMenu.tsx`, `apps/berth/src/views/bar/BarWindow.test.tsx` (le test « no search or window switcher » devient « lists Rechercher with Alt Espace, and no window switcher »), `apps/berth/src/views/settings/pages/General.tsx`, `General.test.tsx`, `tools/render/settings.cjs` s'il fixe le contenu de Général

**Interfaces:**
- Consumes: `intents.openSearch`, `intents.setSearchHotkey` (tâche 10) ; `settings.searchHotkey`, `snapshot.search.hotkey` (tâche 5).

Menu Berth, d'après la maquette : après « Réglages de Berth… », un filet, puis `<MenuItem label="Rechercher" shortcut="Alt Espace" keys="Alt+Space" …>`, puis le filet existant avant la Corbeille. Page Général : un `Switch` « Ouvrir la recherche avec Alt+Espace » sous celui du démarrage, dans le même `Group`. Quand `search.hotkey === "taken"`, la légende `berth-caption` « Alt+Espace est déjà utilisé par une autre application. » apparaît sous le groupe.

- [ ] **Step 1: Write the failing tests:** le menu affiche « Rechercher » avec « Alt Espace » et `aria-keyshortcuts="Alt+Space"`, et le choisir appelle `open_search`. Le switch appelle `set_search_hotkey` avec `false`. La légende n'apparaît qu'avec `taken`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, then render the bar menu and the General page (`tools/render/bar.cjs`, `tools/render/settings.cjs`) and look at them. Expected: PASS, and the renders match the mockup.
- [ ] **Step 5: Commit** `feat(bar): Rechercher in the Berth menu, hotkey switch in General`.

### Task 12: Documentation, revue et recette

**Files:**
- Modify: `crates/berth-core/README.md`, `crates/berth-shell/README.md`, `apps/berth/README.md` (interfaces de recherche), la spec (section « Recherche » : faits mesurés)
- Create: `docs/recette/lot-5.md`

- [ ] **Step 1:** `tools/check.sh` en entier, puis `cargo doc` et TypeDoc sans avertissement.
- [ ] **Step 2:** Revue de la branche entière (`code-review`, puis `simplify`) et correction des points retenus.
- [ ] **Step 3:** Recette sur Windows, après le feu vert de Nova, avec l'état de référence noté avant. Scénarios, chacun avec l'attendu, l'observé et une capture :
  1. Alt+Espace avec le pointeur sur l'écran principal : le panneau s'ouvre centré, la carte au tiers haut. Mesure par `bt wins berth` et capture.
  2. Le même avec le pointeur sur l'écran portrait (déplacé par `bt click` sur une zone vide du bureau de cet écran) : le panneau s'ouvre sur cet écran, à 150 %.
  3. Frappe « chr » (par `bt key`, panneau au premier plan) : Chrome en meilleur résultat. Entrée : Chrome passe au premier plan (ou s'ouvre). Le fermer ensuite s'il n'était pas ouvert avant.
  4. Clic sur l'Explorateur de test (dossier sous `%TEMP%`) pendant que le panneau est ouvert : le panneau se ferme et l'Explorateur garde le premier plan. Échap rend le premier plan à la fenêtre d'avant.
  5. « wifi » puis Entrée : la page Wi-Fi des Paramètres s'ouvre. La fermer.
  6. « 12*7 » puis Entrée : le presse-papiers contient « 84 ». C'est le seul écrasement du presse-papiers, et il est noté.
  7. Un nom de fichier connu de l'index (trouvé d'abord par la sonde `--files`) : le groupe Fichiers le montre en moins de 2 s. Ctrl+Entrée ouvre son dossier dans l'Explorateur, fichier sélectionné. Fermer cette fenêtre.
  8. « Rechercher » du menu Berth : ouvre le panneau.
  9. Réglages › Général, interrupteur coupé : Alt+Espace ne fait plus rien. Remis : il marche de nouveau. Une sonde `--hotkey` lancée avant Berth montre la légende « déjà utilisé ».
  10. Arrêt, `--restore`, puis `bt mon` et `bt taskbars` égaux à l'état de référence.
  Non mesurés, à le dire : Alt+Espace en plein écran exclusif, Windows Search arrêté (service), changement d'échelle à chaud.
- [ ] **Step 4:** Écrire `docs/recette/lot-5.md` (modèle : `docs/recette/lot-1.md`) et les faits mesurés dans la spec, puis commiter : `docs(recette): lot 5`.
- [ ] **Step 5:** Prévenir Nova (SendMessage « Nova ») que le lot 5 est prêt pour la relecture, avec la branche, le dernier commit et le chemin de la recette. Ni push ni merge.
