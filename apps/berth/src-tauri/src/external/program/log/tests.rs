use super::*;

fn log(folder: &Path) -> Log {
    Log::new(folder.join("logs").join("jeu.log"))
}

fn read(folder: &Path) -> String {
    fs::read_to_string(folder.join("logs").join("jeu.log")).unwrap_or_default()
}

const DATE: &str = "2026-12-31 14:05:09";

#[test]
fn a_line_is_dated_and_holds_on_one_line() {
    let folder = tempfile::tempdir().unwrap();
    let (mut log, now) = (log(folder.path()), Instant::now());
    log.write("erreur : a\r\nb\u{1b}[31m", DATE, now);
    assert_eq!(read(folder.path()), format!("{DATE} erreur : a  b [31m\n"));
}

#[test]
fn a_full_log_loses_its_older_half() {
    let folder = tempfile::tempdir().unwrap();
    let mut log = log(folder.path());
    let mut now = Instant::now();
    for n in 0..4000 {
        now += Duration::from_millis(20);
        log.write(&format!("{n:04} {}", "é".repeat(50)), DATE, now);
        assert!(read(folder.path()).len() as u64 <= MAX_BYTES);
    }
    let text = read(folder.path());
    assert!(text.len() as u64 >= MAX_BYTES / 2 - 200);
    assert!(text.contains("\n2026-12-31 14:05:09 3999 "));
    assert!(text.starts_with(DATE), "cut between two lines");
    assert!(!text.contains(" 0000 "));
}

#[test]
fn a_flood_is_counted_and_not_written() {
    let folder = tempfile::tempdir().unwrap();
    let (mut log, now) = (log(folder.path()), Instant::now());
    for _ in 0..1000 {
        log.write("a", DATE, now);
    }
    assert_eq!(read(folder.path()).lines().count(), MAX_PER_SECOND);
    log.write("b", DATE, now + Duration::from_secs(1));
    let text = read(folder.path());
    let last: Vec<_> = text.lines().rev().take(2).collect();
    assert_eq!(last[0], format!("{DATE} b"));
    assert_eq!(last[1], format!("{DATE} 900 lignes de trop, non écrites"));
}

#[test]
fn an_error_output_is_cut_into_lines_of_a_bounded_length() {
    let mut lines = TextLines::default();
    assert_eq!(lines.push(b"un\r\nde"), ["un"]);
    assert_eq!(lines.push("ux é\n\n".as_bytes()), ["deux é"]);
    let long = vec![b'a'; 3 * MAX_LINE];
    assert_eq!(lines.push(&long), [""; 0]);
    assert!(lines.line.len() <= MAX_LINE);
    let cut = format!("{}…", "a".repeat(MAX_LINE));
    assert_eq!(lines.push(b"b\nfin"), [cut]);
    assert_eq!(lines.rest(), Some("fin".to_owned()));
    assert_eq!(lines.rest(), None);
}

#[test]
fn what_berth_notes_is_written_during_a_flood_after_what_was_left_out() {
    let folder = tempfile::tempdir().unwrap();
    let (mut log, now) = (log(folder.path()), Instant::now());
    for _ in 0..150 {
        log.write("x", DATE, now);
    }
    log.note("arrêté (code 1)", DATE);
    log.note("démarré", DATE);
    let text = read(folder.path());
    let last: Vec<_> = text.lines().skip(100).collect();
    let line = |text: &str| format!("{DATE} {text}");
    assert_eq!(
        last,
        [
            line("50 lignes de trop, non écrites"),
            line("arrêté (code 1)"),
            line("démarré")
        ]
    );
    // The program is still held back, and what it lost since is counted from there.
    log.write("x", DATE, now);
    log.write("y", DATE, now + Duration::from_secs(1));
    let text = read(folder.path());
    let last: Vec<_> = text.lines().skip(103).collect();
    assert_eq!(last, [line("1 lignes de trop, non écrites"), line("y")]);
}
