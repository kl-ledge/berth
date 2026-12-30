use std::io::{Cursor, Write};
use std::path::PathBuf;

use tempfile::TempDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::*;

const GOOD: &str = r#"{ "id": "alpha", "name": "Alpha", "description": "Un essai.", "sizes": ["small"], "version": "1.0.0" }"#;

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
}

/// An archive of `files` (name, content); a name that ends with `/` is a folder.
fn zip(files: &[(&str, &str)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        if name.ends_with('/') {
            writer.add_directory(*name, options()).unwrap();
        } else {
            writer.start_file(*name, options()).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
    }
    writer.finish().unwrap().into_inner()
}

/// `bytes` with `from` written over by `to`, of the same length, wherever it is: names that
/// the writer would not take.
fn patched(mut bytes: Vec<u8>, from: &str, to: &str) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut seen = 0;
    for at in 0..=bytes.len() - from.len() {
        if bytes[at..].starts_with(from.as_bytes()) {
            bytes[at..at + to.len()].copy_from_slice(to.as_bytes());
            seen += 1;
        }
    }
    assert!(seen >= 2, "in the local header and in the central one");
    bytes
}

struct Bench {
    root: TempDir,
}

impl Bench {
    fn new() -> Bench {
        Bench {
            root: tempfile::tempdir().unwrap(),
        }
    }

    fn staged(&self) -> PathBuf {
        self.root.path().join("widgets/.staging-1")
    }

    fn unpack(&self, bytes: &[u8]) -> Result<Manifest, Refused> {
        let archive = self.root.path().join("photos.zip");
        fs::write(&archive, bytes).unwrap();
        fs::create_dir_all(self.root.path().join("widgets")).unwrap();
        unpack(&archive, &self.staged())
    }

    /// The line `bytes` is refused with, once it is sure that nothing is left of it.
    fn refused(&self, bytes: &[u8]) -> String {
        let refused = self.unpack(bytes).expect_err("a refusal");
        let widgets = self.root.path().join("widgets");
        assert_eq!(fs::read_dir(widgets).unwrap().count(), 0, "{refused:?}");
        let beside: Vec<_> = fs::read_dir(self.root.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(beside.len(), 2, "written beside: {beside:?}");
        refused.line("photos.zip")
    }

    /// The files unpacked, by path, sorted.
    fn files(&self) -> Vec<String> {
        fn walk(folder: &Path, prefix: &str, files: &mut Vec<String>) {
            for entry in fs::read_dir(folder).unwrap() {
                let entry = entry.unwrap();
                let name = format!("{prefix}{}", entry.file_name().to_str().unwrap());
                if entry.path().is_dir() {
                    walk(&entry.path(), &format!("{name}/"), files);
                } else {
                    files.push(name);
                }
            }
        }
        let mut files = Vec::new();
        walk(&self.staged(), "", &mut files);
        files.sort();
        files
    }
}

/// The line `bytes` is refused with.
fn refused(bytes: &[u8]) -> String {
    Bench::new().refused(bytes)
}

/// A good widget with one more file.
fn with(name: &str, content: &str) -> Vec<u8> {
    zip(&[("widget.json", GOOD), ("view.js", "1"), (name, content)])
}

#[test]
fn a_widget_at_the_root_is_unpacked() {
    let bench = Bench::new();
    let bytes = zip(&[
        ("widget.json", GOOD),
        ("view.js", "let a = 1;"),
        ("img/", ""),
        ("img/a.svg", "<svg/>"),
    ]);
    let manifest = bench.unpack(&bytes).unwrap();
    assert_eq!(manifest.id.as_str(), "alpha");
    assert_eq!(bench.files(), ["img/a.svg", "view.js", "widget.json"]);
    assert_eq!(
        fs::read_to_string(bench.staged().join("view.js")).unwrap(),
        "let a = 1;"
    );
}

#[test]
fn a_widget_in_one_top_folder_is_unpacked_without_it() {
    let bench = Bench::new();
    let bytes = zip(&[
        ("alpha-main/", ""),
        ("alpha-main/widget.json", GOOD),
        ("alpha-main/view.js", "1"),
    ]);
    assert_eq!(bench.unpack(&bytes).unwrap().name, "Alpha");
    assert_eq!(bench.files(), ["view.js", "widget.json"]);
}

#[test]
fn what_macos_adds_is_left_out() {
    let bench = Bench::new();
    let bytes = zip(&[
        ("alpha/widget.json", GOOD),
        ("alpha/view.js", "1"),
        ("alpha/.DS_Store", "x"),
        (".DS_Store", "x"),
        ("__MACOSX/", ""),
        ("__MACOSX/alpha/._widget.json", "x"),
    ]);
    bench.unpack(&bytes).unwrap();
    assert_eq!(bench.files(), ["view.js", "widget.json"]);
}

#[test]
fn the_backslashes_of_older_windows_tools_separate_names() {
    let bench = Bench::new();
    let bytes = zip(&[
        ("a/widget.json", GOOD),
        ("a/view.js", "1"),
        ("a/img/b.svg", "2"),
    ]);
    let bytes = patched(bytes, "a/img/b.svg", "a\\img\\b.svg");
    bench.unpack(&bytes).unwrap();
    assert_eq!(bench.files(), ["img/b.svg", "view.js", "widget.json"]);
}

#[test]
fn an_archive_without_a_widget_says_so() {
    let absent = "« photos.zip » ne contient pas de widget.json.";
    assert_eq!(refused(&zip(&[("a.png", "1")])), absent);
    assert_eq!(refused(&zip(&[])), absent);
    let misplaced =
        "widget.json doit être à la racine de « photos.zip » ou dans son unique dossier.";
    assert_eq!(refused(&zip(&[("a/b/widget.json", GOOD)])), misplaced);
    let two = zip(&[("a/widget.json", GOOD), ("a/view.js", "1"), ("b/c.js", "1")]);
    assert_eq!(refused(&two), misplaced);
}

#[test]
fn what_is_not_an_archive_or_is_damaged_is_refused() {
    let line = "« photos.zip » n’est pas une archive lisible.";
    assert_eq!(refused(b"hello"), line);
    assert_eq!(refused(b""), line);
    let whole = zip(&[("widget.json", GOOD), ("view.js", "1")]);
    assert_eq!(refused(&whole[..whole.len() / 2]), line);
    // Its content no longer has the checksum it announces.
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in [("widget.json", GOOD), ("view.js", "let before = 1;")] {
        writer.start_file(name, stored).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    let mut damaged = writer.finish().unwrap().into_inner();
    let at = damaged.windows(6).position(|w| w == b"before").unwrap();
    damaged[at] = b'B';
    assert_eq!(refused(&damaged), line);
}

#[test]
fn a_bad_manifest_gives_its_own_line() {
    let no_sizes = r#"{ "id": "alpha", "name": "A", "description": "D." }"#;
    let bytes = zip(&[("widget.json", no_sizes), ("view.js", "1")]);
    assert_eq!(refused(&bytes), "widget.json : « sizes » est absent.");
    let bytes = zip(&[("widget.json", GOOD)]);
    assert_eq!(refused(&bytes), "view.js est absent.");
}

#[test]
fn a_name_that_leaves_the_folder_or_that_windows_changes_is_refused() {
    let line = "« photos.zip » contient un nom de fichier que Berth refuse.";
    for name in [
        "../a.js",
        "img/../../a.js",
        "/a.js",
        "//b/a.js",
        "C:/a.js",
        "C:a.js",
        "..\\a.js",
        "\\\\b\\a.js",
        "./a.js",
        "img//a.js",
        "a.js:b",
        "a.js.",
        "a.js ",
        "nul",
        "img/COM1.txt",
        "a\u{1}.js",
        "a?.js",
    ] {
        // The writer normalises some names, so each is written over a plain one.
        let plain = "z".repeat(name.len());
        let bytes = patched(with(&plain, "1"), &plain, name);
        assert_eq!(refused(&bytes), line, "{name:?}");
    }
    assert_eq!(refused(&with(&"a".repeat(256), "1")), line);
}

#[test]
fn a_link_is_refused_by_its_type() {
    let line = "« photos.zip » contient un lien.";
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in [("widget.json", GOOD), ("view.js", "1")] {
        writer.start_file(name, options()).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    writer.add_symlink("img", "..", options()).unwrap();
    assert_eq!(refused(&writer.finish().unwrap().into_inner()), line);

    assert!(is_link(0o120777 << 16), "a Unix link");
    assert!(is_link(0o020666 << 16), "a device");
    assert!(is_link(0x0410), "a Windows link to a folder");
    assert!(!is_link(0));
    assert!(!is_link(0o100644 << 16 | 0x20));
    assert!(!is_link(0o040755 << 16 | 0x10));
}

#[test]
fn two_entries_windows_would_mix_up_are_refused() {
    let line = "« photos.zip » contient deux fois le même fichier.";
    assert_eq!(refused(&with("VIEW.js", "2")), line);
    assert_eq!(refused(&with("view.js/a.js", "2")), line);
    let accents = zip(&[
        ("widget.json", GOOD),
        ("view.js", "1"),
        ("été.svg", "1"),
        ("ÉTÉ.svg", "2"),
    ]);
    assert_eq!(refused(&accents), line);
    let twice = patched(with("wiev.js", "2"), "wiev.js", "view.js");
    assert_eq!(refused(&twice), line);
    // One folder written in two ways is still one folder.
    let bench = Bench::new();
    let folders = zip(&[
        ("widget.json", GOOD),
        ("view.js", "1"),
        ("img/", ""),
        ("img/a.svg", "1"),
    ]);
    bench.unpack(&folders).unwrap();
}

#[test]
fn over_100_mib_unpacked_is_refused_whatever_the_archive_claims() {
    let line = "« photos.zip » dépasse 100 Mio une fois décompressé.";
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in [("widget.json", GOOD), ("view.js", "1")] {
        writer.start_file(name, options()).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    let zeros = vec![0; 1024 * 1024];
    for name in ["a.bin", "b.bin"] {
        writer.start_file(name, options()).unwrap();
        for _ in 0..51 {
            writer.write_all(&zeros).unwrap();
        }
    }
    let mut bytes = writer.finish().unwrap().into_inner();
    assert!(bytes.len() < 1024 * 1024);
    assert_eq!(refused(&bytes), line);

    // The same, both files claiming to hold one byte: more than that is damage.
    let claimed = (51 * 1024 * 1024_u32).to_le_bytes();
    let mut lies = 0;
    for at in 0..bytes.len() - 4 {
        if bytes[at..at + 4] == claimed {
            bytes[at..at + 4].copy_from_slice(&1_u32.to_le_bytes());
            lies += 1;
        }
    }
    assert!(lies >= 2, "one per central header at least");
    let damaged = "« photos.zip » n’est pas une archive lisible.";
    assert_eq!(refused(&bytes), damaged);
}

#[test]
fn unpacking_stops_at_the_limit_and_writes_nothing_past_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.bin");
    let mut left = 100_000;
    // A source without an end, which announces nothing.
    let mut file = File::create(&path).unwrap();
    let stopped = copy(&mut io::repeat(0), &mut file, &mut left);
    assert!(matches!(stopped, Err(Refused::TooLarge)), "{stopped:?}");
    assert!(fs::metadata(&path).unwrap().len() <= 100_000);

    // What one file took is no longer there for the next.
    let mut left = 100_000;
    let mut file = File::create(&path).unwrap();
    copy(&mut io::repeat(0).take(60_000), &mut file, &mut left).unwrap();
    assert_eq!(left, 40_000);
    let stopped = copy(&mut io::repeat(0).take(40_001), &mut file, &mut left);
    assert!(matches!(stopped, Err(Refused::TooLarge)), "{stopped:?}");
}

#[test]
fn over_2000_entries_are_refused_folders_included() {
    let line = "« photos.zip » contient plus de 2 000 fichiers et dossiers.";
    let many = |count: usize| {
        let names: Vec<_> = (0..count).map(|i| format!("{i}.js")).collect();
        let mut files = vec![("widget.json", GOOD), ("view.js", "1")];
        files.extend(names.iter().map(|name| (name.as_str(), "")));
        zip(&files)
    };
    Bench::new().unpack(&many(1_998)).unwrap();
    assert_eq!(refused(&many(1_999)), line);
    // Few entries, each deep in folders of its own.
    let deep: Vec<_> = (0..20)
        .map(|i| format!("{i}/{}a.js", "a/".repeat(120)))
        .collect();
    let mut files = vec![("widget.json", GOOD), ("view.js", "1")];
    files.extend(deep.iter().map(|name| (name.as_str(), "")));
    assert_eq!(refused(&zip(&files)), line);
}

#[test]
fn a_folder_already_there_is_left_alone() {
    let bench = Bench::new();
    fs::create_dir_all(bench.staged()).unwrap();
    fs::write(bench.staged().join("mine"), "1").unwrap();
    assert!(matches!(
        bench.unpack(&with("a.js", "1")),
        Err(Refused::Disk(_))
    ));
    assert_eq!(bench.files(), ["mine"]);
}
