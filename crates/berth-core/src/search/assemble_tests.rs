//! Tests of result assembly.

use super::*;

fn search() -> Search {
    let mut s = Search::new(Usage::default());
    let app = |id: &str, name: &str| AppEntry {
        id: id.into(),
        name: name.into(),
        icon_id: None,
    };
    s.set_apps(vec![
        app("chrome", "Google Chrome"),
        app("calc", "Calculatrice"),
        app("code", "Visual Studio Code"),
        app("discord", "Discord"),
        app("foo-uninstall", "Désinstaller Foo"),
        app("spotify", "Spotify"),
        app("steam", "Steam"),
        app("terminal", "Terminal"),
    ]);
    s
}

#[test]
fn top_hit_is_removed_from_its_group() {
    let r = search().query(1, "chr");
    assert_eq!(r.top.as_ref().unwrap().title, "Google Chrome");
    assert!(r
        .groups
        .iter()
        .all(|g| g.hits.iter().all(|h| h.title != "Google Chrome")));
}

#[test]
fn uninstallers_are_dropped() {
    assert!(search().apps().iter().all(|a| a.name != "Désinstaller Foo"));
}

#[test]
fn calc_is_top_and_web_is_last() {
    let r = search().query(2, "12*7");
    assert_eq!(r.top.as_ref().unwrap().kind, Kind::Calc);
    assert_eq!(r.top.as_ref().unwrap().title, "= 84");
    assert_eq!(r.groups.last().unwrap().kind, Kind::Web);
}

#[test]
fn usage_breaks_ties_but_never_beats_a_better_match() {
    let mut s = search();
    for _ in 0..50 {
        s.opened("app:steam");
    }
    let r = s.query(3, "s");
    assert_eq!(r.top.unwrap().title, "Steam");
    let r = s.query(4, "spotify");
    assert_eq!(r.top.unwrap().title, "Spotify");
}

#[test]
fn empty_query_lists_six_apps_most_opened_first() {
    let mut s = search();
    s.opened("app:discord");
    let r = s.query(5, "   ");
    assert!(r.top.is_none());
    assert_eq!(r.groups.len(), 1);
    assert_eq!(r.groups[0].hits.len(), 6);
    assert_eq!(r.groups[0].hits[0].title, "Discord");
    assert_eq!(r.groups[0].hits[1].title, "Calculatrice");
}

#[test]
fn caps_and_group_order() {
    let mut s = search();
    let many = (0..9).map(|i| AppEntry {
        id: format!("e{i}"),
        name: format!("Editor {i}"),
        icon_id: None,
    });
    let mut apps = s.apps().to_vec();
    apps.extend(many);
    s.set_apps(apps);
    let r = s.query(6, "e");
    assert!(r
        .groups
        .iter()
        .any(|g| g.kind == Kind::App && g.hits.len() == 5));
    let kinds: Vec<_> = r.groups.iter().map(|g| g.kind).collect();
    assert!(kinds.windows(2).all(|w| w[0] < w[1]));
    assert!(r.groups.iter().all(|g| match g.kind {
        Kind::App => g.hits.len() <= 5,
        Kind::Setting => g.hits.len() <= 4,
        _ => g.hits.len() <= 5,
    }));
}

#[test]
fn results_without_files_have_no_file_group() {
    assert!(search()
        .query(7, "chrome")
        .groups
        .iter()
        .all(|g| g.kind != Kind::File));
}

#[test]
fn files_never_take_the_top_hit_and_unknown_files_have_no_target() {
    let mut s = search();
    let f = FileEntry {
        path: r"C:\Users\u\Documents\chrome.txt".into(),
        name: "chrome.txt".into(),
        folder: r"C:\Users\u\Documents".into(),
    };
    let r = s.with_files(8, "chrome", vec![f]);
    assert_eq!(r.top.unwrap().kind, Kind::App);
    assert!(matches!(
        s.target(r"file:C:\Users\u\Documents\chrome.txt", true),
        Some(Target::Reveal(_))
    ));
    assert!(s
        .target(r"file:C:\Windows\System32\cmd.exe", false)
        .is_none());
    assert!(s.target("setting:ms-settings:../../evil", false).is_none());
}

#[test]
fn query_is_truncated() {
    let long = format!("{}é{}", "a".repeat(199), "b".repeat(9_000));
    let r = search().query(9, &long);
    let web = r.groups.last().unwrap().hits.last().unwrap();
    let typed = web.key.strip_prefix("web:").unwrap();
    assert_eq!(typed.chars().count(), 200);
    assert!(typed.ends_with('é'));
    assert!(web.title.chars().count() < 200 + 40);
}

#[test]
fn opening_counts_apps_and_settings_only() {
    let mut s = search();
    s.opened("app:steam");
    s.opened("setting:ms-settings:sound");
    s.opened("web:x");
    s.opened("file:C:\\a");
    assert_eq!(s.usage().counts.len(), 2);
}

#[test]
fn opened_says_whether_it_counted() {
    let mut s = search();
    assert!(s.opened("app:steam"));
    assert!(!s.opened("app:unknown"));
    assert!(!s.opened("web:x"));
    assert_eq!(s.usage().count("app:steam"), 1);
}

#[test]
fn total_rows_never_exceed_fourteen_and_web_stays() {
    let mut s = search();
    let mut apps = s.apps().to_vec();
    apps.extend((0..9).map(|i| AppEntry {
        id: format!("s{i}"),
        name: format!("Son app {i}"),
        icon_id: None,
    }));
    s.set_apps(apps);
    let files: Vec<FileEntry> = (0..5)
        .map(|i| FileEntry {
            path: format!(r"C:\d\son{i}.txt"),
            name: format!("son{i}.txt"),
            folder: r"C:\d".into(),
        })
        .collect();
    let r = s.with_files(10, "s", files);
    let rows: usize =
        r.groups.iter().map(|g| g.hits.len()).sum::<usize>() + usize::from(r.top.is_some());
    assert!(rows <= 14, "{rows} rows");
    assert_eq!(rows, 14);
    assert_eq!(r.groups.last().unwrap().kind, Kind::Web);
    assert!(r.groups.iter().any(|g| g.kind == Kind::App));
}

#[test]
fn only_displayed_files_have_a_target() {
    let mut s = search();
    let file = |n: &str| FileEntry {
        path: format!(r"C:\d\{n}"),
        name: n.into(),
        folder: r"C:\d".into(),
    };
    let files: Vec<FileEntry> = (0..7).map(|i| file(&format!("zz{i}.txt"))).collect();
    let r = s.with_files(11, "zz", files);
    let shown = r.groups.iter().find(|g| g.kind == Kind::File).unwrap();
    assert_eq!(shown.hits.len(), 5);
    assert!(s.target(&shown.hits[0].key, false).is_some());
    assert!(s.target(r"file:C:\d\zz6.txt", false).is_none());
    s.with_files(12, "  ", vec![file("a")]);
    assert!(s.target(r"file:C:\d\a", false).is_none());
}

/// Top hit then settings group, in display order.
fn settings_titles(r: &Results) -> Vec<String> {
    let top = r.top.iter().filter(|h| h.kind == Kind::Setting);
    let group = r
        .groups
        .iter()
        .filter(|g| g.kind == Kind::Setting)
        .flat_map(|g| g.hits.iter());
    top.chain(group).map(|h| h.title.clone()).collect()
}

#[test]
fn settings_ties_keep_the_table_order() {
    let position = |titles: &[String], t: &str| titles.iter().position(|x| x == t).unwrap();
    let titles = settings_titles(&search().query(13, "programmes"));
    assert!(
        position(&titles, "Applications installées")
            < position(&titles, "Applications au démarrage"),
        "{titles:?}"
    );
    let titles = settings_titles(&search().query(14, "reseau"));
    assert!(
        position(&titles, "Wi-Fi") < position(&titles, "Ethernet"),
        "{titles:?}"
    );
}
