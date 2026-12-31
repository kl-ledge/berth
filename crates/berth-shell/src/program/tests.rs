//! The programs of these tests are this very test binary, started again on one of the
//! `helper_…` tests, which do nothing unless they are asked for by name.

use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::time::Instant;

use windows::Win32::Foundation::WAIT_TIMEOUT;
use windows::Win32::Security::SECURITY_ATTRIBUTES;
use windows::Win32::System::JobObjects::{
    JobObjectBasicProcessIdList, QueryInformationJobObject, JOBOBJECT_BASIC_PROCESS_ID_LIST,
};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};

use super::*;
use crate::process::{seen, Seen};

const MARK: &str = ">> ";
const PATIENCE: Duration = Duration::from_secs(10);

/// The arguments that run the helper `name` of this file alone, then `more`, which the test
/// harness takes for names of tests that do not exist.
fn helper(name: &str, more: &[&str]) -> Vec<OsString> {
    let name = format!("program::tests::{name}");
    let own = ["--exact", &name, "--ignored", "--nocapture"];
    own.iter().chain(more).map(OsString::from).collect()
}

/// Whether this process was started as a helper, and not by `cargo test -- --ignored`.
fn is_helper() -> bool {
    std::env::args().any(|argument| argument == "--exact")
}

fn this_binary() -> PathBuf {
    std::env::current_exe().unwrap()
}

/// What a helper said: its marked lines.
fn said(output: impl Read) -> Vec<String> {
    let lines = BufReader::new(output).lines().map_while(Result::ok);
    lines
        .filter_map(|line| Some(line.split_once(MARK)?.1.to_owned()))
        .collect()
}

fn run(name: &str, more: &[&str], folder: &Path) -> Vec<String> {
    let (program, pipes) = Program::start(&this_binary(), &helper(name, more), folder).unwrap();
    let said = said(pipes.output);
    assert_eq!(program.wait(PATIENCE).unwrap(), Some(0), "{said:?}");
    said
}

/// A shell that waits for a program of its own, for a minute.
fn start_two() -> (Program, Pipes) {
    let shell = system_dir().join("cmd.exe");
    let args = ["/d", "/c", "ping.exe", "-n", "60", "127.0.0.1"].map(OsString::from);
    Program::start(&shell, &args, &std::env::temp_dir()).unwrap()
}

/// The processes of `program`'s job, with their creation times, once there are `count`.
fn members(program: &Program, count: usize) -> Vec<(u32, u64)> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        // The header holds two counts and one id: room for 32 more.
        let mut list = [JOBOBJECT_BASIC_PROCESS_ID_LIST::default(); 33];
        // SAFETY: `list` is writable for the length given.
        unsafe {
            QueryInformationJobObject(
                Some(HANDLE(program.job.as_raw_handle())),
                JobObjectBasicProcessIdList,
                list.as_mut_ptr().cast(),
                u32::try_from(size_of_val(&list)).unwrap(),
                None,
            )
        }
        .unwrap();
        let listed = list[0].NumberOfProcessIdsInList as usize;
        // SAFETY: Windows wrote `listed` ids from there on, within `list`.
        let ids = unsafe {
            std::slice::from_raw_parts((&raw const list[0].ProcessIdList).cast::<usize>(), listed)
        };
        let running: Vec<_> = ids
            .iter()
            .filter_map(|&id| match seen(u32::try_from(id).unwrap()) {
                Seen::Running { created } => Some((u32::try_from(id).unwrap(), created)),
                _ => None,
            })
            .collect();
        if running.len() >= count {
            return running;
        }
        assert!(Instant::now() < deadline, "only {running:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Asserts that every one of `members` is gone within 2 s.
fn assert_gone(members: &[(u32, u64)]) {
    let deadline = Instant::now() + Duration::from_secs(2);
    for &(pid, created) in members {
        while seen(pid) == (Seen::Running { created }) {
            assert!(Instant::now() < deadline, "{pid} still runs");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn the_program_of_a_program_ends_with_it() {
    let (dropped, _pipes) = start_two();
    let two = members(&dropped, 2);
    drop(dropped);
    assert_gone(&two);

    let (killed, _pipes) = start_two();
    let two = members(&killed, 2);
    killed.kill().unwrap();
    assert!(killed.wait(PATIENCE).unwrap().is_some());
    assert_gone(&two);
}

#[test]
fn programs_end_when_the_process_that_holds_them_is_killed() {
    let mut holder = Command::new(this_binary())
        .args(helper("helper_holds_a_program", &[]))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(holder.stdout.take().unwrap()).lines();
    let told = lines.find_map(|line| Some(line.ok()?.split_once(MARK)?.1.to_owned()));
    // `Child::kill` is `TerminateProcess`: nothing of the holder runs any more.
    holder.kill().unwrap();
    holder.wait().unwrap();
    let members: Vec<(u32, u64)> = serde_json::from_str(&told.unwrap()).unwrap();
    assert!(members.len() >= 2, "{members:?}");
    assert_gone(&members);
}

#[test]
#[ignore = "a helper"]
fn helper_holds_a_program() {
    if !is_helper() {
        return;
    }
    let (program, _pipes) = start_two();
    let members = serde_json::to_string(&members(&program, 2)).unwrap();
    println!("{MARK}{members}");
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
fn a_program_cannot_start_another_outside_its_job() {
    let said = run("helper_breaks_away", &[], &std::env::temp_dir());
    assert_eq!(said, ["refused"]);
}

#[test]
#[ignore = "a helper"]
fn helper_breaks_away() {
    use std::os::windows::process::CommandExt;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    if !is_helper() {
        return;
    }
    let away = Command::new(system_dir().join("where.exe"))
        .creation_flags(CREATE_BREAKAWAY_FROM_JOB)
        .spawn();
    println!("\n{MARK}{}", if away.is_err() { "refused" } else { "away" });
}

#[test]
fn a_program_gets_its_pipes_and_no_other_handle() {
    let inheritable = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap(),
        bInheritHandle: true.into(),
        ..Default::default()
    };
    // SAFETY: the attributes live through the call; the new handle has no other owner.
    let event = unsafe {
        let event = CreateEventW(Some(&raw const inheritable), true, false, None).unwrap();
        OwnedHandle::from_raw_handle(event.0)
    };
    let number = (event.as_raw_handle() as usize).to_string();
    run("helper_sets_an_event", &[&number], &std::env::temp_dir());
    // SAFETY: a wait of no time on a live handle.
    let set = unsafe { WaitForSingleObject(HANDLE(event.as_raw_handle()), 0) };
    assert_eq!(set, WAIT_TIMEOUT);
}

#[test]
#[ignore = "a helper"]
fn helper_sets_an_event() {
    if !is_helper() {
        return;
    }
    let number: usize = std::env::args().next_back().unwrap().parse().unwrap();
    // SAFETY: the handle is most likely not one of this process, which Windows then says.
    let _ = unsafe { SetEvent(HANDLE(number as *mut c_void)) };
}

#[test]
fn a_program_gets_its_folder_and_its_arguments_whole() {
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path().join("l’été à deux");
    std::fs::create_dir(&folder).unwrap();
    let sent = [r"C:\a b\", r#"dit "oui""#, "", "été", r#"a\"b"#];
    let mut expected = vec![format!("{:?}", folder.file_name().unwrap())];
    expected.extend(sent.iter().map(|argument| format!("{argument:?}")));
    assert_eq!(run("helper_says_what_it_got", &sent, &folder), expected);
}

#[test]
#[ignore = "a helper"]
fn helper_says_what_it_got() {
    if !is_helper() {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    println!("\n{MARK}{:?}", folder.file_name().unwrap());
    let own = 1 + helper("", &[]).len();
    for argument in std::env::args().skip(own) {
        println!("{MARK}{argument:?}");
    }
}

#[test]
fn a_program_reads_and_writes_through_its_pipes() {
    use std::io::Write;
    let shell = system_dir().join("sort.exe");
    let (program, mut pipes) = Program::start(&shell, &[], &std::env::temp_dir()).unwrap();
    assert_eq!(program.wait(Duration::from_millis(100)).unwrap(), None);
    pipes.input.write_all(b"b\r\na\r\n").unwrap();
    drop(pipes.input);
    let mut sorted = String::new();
    pipes.output.read_to_string(&mut sorted).unwrap();
    assert_eq!(sorted, "a\r\nb\r\n");
    assert_eq!(program.wait(PATIENCE).unwrap(), Some(0));
}

#[test]
fn a_file_that_is_no_program_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.exe");
    assert!(Program::start(&path, &[], folder.path()).is_err());
    std::fs::write(&path, "texte").unwrap();
    assert!(Program::start(&path, &[], folder.path()).is_err());
    let cut = [OsString::from("a\0b")];
    assert!(Program::start(&system_dir().join("sort.exe"), &cut, folder.path()).is_err());
}

#[test]
fn a_launcher_is_looked_for_in_whole_folders_only() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("node.exe"), "").unwrap();
    std::fs::create_dir(folder.path().join("py.exe")).unwrap();
    let path = std::env::join_paths([Path::new("."), Path::new(""), folder.path()]).unwrap();
    let found = find_in(&path, "node.exe");
    assert_eq!(found, Some(folder.path().join("node.exe")));
    assert_eq!(find_in(&path, "py.exe"), None);
    // `Cargo.toml` is in the current folder of the tests.
    assert_eq!(find_in(&path, "Cargo.toml"), None);
}

#[test]
fn powershell_is_windows_own() {
    assert!(powershell().is_absolute() && powershell().is_file());
}

#[test]
fn what_a_program_leaves_behind_ends_with_it() {
    // `start /b` gives the child the same output, which would otherwise stay open for a minute.
    let shell = system_dir().join("cmd.exe");
    let args = [
        "/d",
        "/c",
        "start",
        "/b",
        "ping.exe",
        "-n",
        "60",
        "127.0.0.1",
    ];
    let args = args.map(OsString::from);
    let (program, mut pipes) = Program::start(&shell, &args, &std::env::temp_dir()).unwrap();
    let begun = Instant::now();
    assert_eq!(program.wait(PATIENCE).unwrap(), Some(0));
    let mut rest = Vec::new();
    pipes.output.read_to_end(&mut rest).unwrap();
    assert!(begun.elapsed() < PATIENCE, "the output stayed open");
}

#[test]
fn another_child_of_berth_does_not_keep_a_pipe_open() {
    let sort = system_dir().join("sort.exe");
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        let others = scope.spawn(|| {
            let mut others = Vec::new();
            while !stop.load(std::sync::atomic::Ordering::Relaxed) && others.len() < 40 {
                let mut other = Command::new(system_dir().join("ping.exe"));
                other.args(["-n", "60", "127.0.0.1"]).stdout(Stdio::null());
                others.push(crate::spawn::spawn(&mut other).unwrap());
            }
            others
        });
        let mut codes = Vec::new();
        for _ in 0..20 {
            let (program, pipes) = Program::start(&sort, &[], &std::env::temp_dir()).unwrap();
            // Its end of input is only seen when no other process holds this pipe.
            drop(pipes.input);
            codes.push(program.wait(PATIENCE));
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        for mut other in others.join().unwrap() {
            other.kill().unwrap();
            other.wait().unwrap();
        }
        for code in codes {
            assert_eq!(code.unwrap(), Some(0));
        }
    });
}
