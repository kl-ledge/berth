# 0003 — Guard process: a second Berth process that gives Windows back its session

## Context

From lot 2 on, Berth changes the Windows session: it hides the native taskbar and reserves screen space. The owner's rule is that Windows never stays without its taskbar: if Berth is killed or crashes, the session goes back to plain Windows, and Berth is not started again. Code inside the app cannot run when the app is killed (`taskkill /F`, a crash in native code, Task Manager's End task), so the undo has to live elsewhere. Lot 1 changes nothing yet, but the mechanism must exist and be proven before lot 2 relies on it.

## Decision

- **A separate guard process.** At start the app runs its own executable again as `berth --guard <pid> <created>`, its process id and creation time. `main` recognises the flag before Tauri runs: no builder, no window, no webview, no single-instance check (otherwise the plugin would see the guard as a second Berth). The guard waits for the app to end, applies what is left in the marker, logs, and exits. All of it is `berth-shell::guard`.
- **It never relaunches Berth.** The owner decided that a dead Berth means plain Windows. A relaunch loop could also keep a crashing Berth in front of a user who cannot reach anything else.
- **Process identity.** A process is named by its id plus its creation time (`GetProcessTimes`, `berth-shell::process`); Windows reuses ids, never that pair.
- **Waiting on a handle.** `OpenProcess(SYNCHRONIZE | QUERY_LIMITED_INFORMATION)`, a check that the process's creation time is the parent's, then `WaitForSingleObject(INFINITE)`: an open handle keeps naming the same process even if its id is reused. `ERROR_INVALID_PARAMETER` from the open, or another creation time, means the parent is already gone: straight to the marker. Any other open error, or `WAIT_FAILED`, means the guard cannot tell: it logs and leaves the marker for the next start.
- **Marker life cycle.** `run_dir()/guard.json`, versioned JSON `{ "version": 1, "owner": { "pid": …, "created": … }, "actions": [] }`, written atomically (temporary file then rename, as the settings are). `RestoreAction` is an empty enum in lot 1; lot 2 adds the taskbar's actions without changing the format.
  The owner decides who may act on a marker. Two Berth runs overlap for a moment when the user quits and relaunches at once: the single-instance lock is released when the app starts exiting, before its process ends, so the new run writes its marker while the old process and its guard are still there.
  1. Start: a marker whose owner no longer runs (its id names nothing, or a process created at another time) was left by a run whose guard did not act; it is applied and removed (`start: previous run did not exit cleanly, restored N action(s)`). A marker whose owner still runs, or whose owner Windows will not report on, is left alone; the new run's own marker then replaces it, and the old run's guard leaves that one alone.
  2. Start, once Berth will run: write the marker, then spawn the guard. In this order, a crash between the two leaves a marker for the next start; spawning first could let a guard find no marker for a run that then crashed.
  3. Clean exit (Tauri `RunEvent::Exit`, reached by « Quitter Berth », or `WM_ENDSESSION` on the shell's hidden event window when the session ends): apply the actions of the app's own marker, remove it only if it is still its own, log `quit: clean exit`. It runs once, whichever comes first.
  4. The guard wakes: its parent's marker → apply, remove, `guard: parent exited, restored N action(s)`; no marker → `guard: parent exited cleanly`; another run's marker → left alone, `guard: parent exited cleanly; the marker of another run is left alone`.
  A marker that cannot be read or parsed, or of another version, counts as empty and is removed.
- **Job breakaway.** The guard is created with `DETACHED_PROCESS | CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB` and null standard handles. If the app runs inside a job that ends its processes together (some launchers, terminals, IDE runners), a guard in the same job would die with the app and be useless. A job without `JOB_OBJECT_LIMIT_BREAKAWAY_OK` refuses the flag with `ERROR_ACCESS_DENIED`; the guard is then started inside the job, and the log says which happened (`guard: spawned outside any job` or `guard: spawned inside the job, which refuses breakaway`). The next start still applies the marker in that case.
- **Log.** App and guard share `run_dir()/berth.log` (`berth-shell::log_line`): one line per event written in one call, renamed `berth.log.1` past 1 MiB.

## Consequences

- Measured on the Task 14 bench: two `berth.exe` processes while Berth runs; killing the app alone leaves none after 2 s, `guard: parent exited, restored 0 action(s)` in the log and no `guard.json`; « Quitter Berth » ends both, with `quit: clean exit` then `guard: parent exited cleanly`.
- Overlapping runs never undo each other: each actor checks the owner first. Unit-tested (`settle_leaves_the_marker_of_a_newer_run_alone`, `a_live_process_marker_is_neither_cleared_nor_pending_for_another`). On the bench, a relaunch issued right after « Quitter Berth » started about when the old guard finished, so the overlap itself was not reproduced; the new run's marker survived.
- Accepted race: checking the owner and removing the file are two steps; a Berth that writes its marker between them (a few microseconds) could lose it. Its own guard then logs a clean exit, and nothing would be restored if that run crashed.
- A marker whose owner Windows will not report on (access denied) stays until a start finds its owner gone.
- Two processes rotating the log at the same instant may lose a line; acceptable for a diagnostic log.
- A guard killed together with the app (Task Manager's End process tree) cannot act; the next start applies the marker.
