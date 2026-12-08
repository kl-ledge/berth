# 0009 — Search sources and the Alt+Space hotkey

Status: written (lot 5 task 8); the opening of each kind of app id, the clipboard and a real Alt+Space press are not measured yet (acceptance run, task 12).

## Context

Hiding the native taskbar (ADR 0005) takes the Start button and its search box with it. Berth's search panel replaces them: launch an application, open a Settings page or a file, do a calculation.

The panel needs four sources. Windows already keeps the list of installed applications and an index of files. Berth must not rebuild either (an index of its own would cost disk, memory and a folder watcher for what Windows Search does already). Ranking, on the other hand, must stay in Berth: acronyms and open counts are not something Windows Search gives.

## Decision

- **Applications**: the Applications folder (`shell:AppsFolder`, `berth-shell::apps`). It holds desktop programs and Store applications, which a scan of the Start menu shortcut folders would miss.
  - The id of an entry is `SIGDN_PARENTRELATIVEPARSING`: the AppID that `Get-StartApps` shows. It is opened through `shell:AppsFolder\<id>` (`launch.rs`).
  - Each entry has its name, its id and a 48 px icon. The module does not rank, filter or cache.
  - Measured (debug build, owner's machine, Windows 26H2 build 26300): 199 apps, all with a 48 px icon, read in 2850 ms on an STA thread. So the list is read at start, and read again on opening only if the last read is older than 60 s. A rescan keeps the icon already extracted for an app id it has seen, so an app whose icon changes keeps its old icon until Berth restarts.
- **Files**: the Windows Search index, through WinRT `Windows.Storage.Search` (`berth-shell::files`).
  - Query: the profile folder, deep, `OnlyUseIndexer`, one AQS term `System.FileName:~="word"` per word, sorted by date modified, newest first. Nothing walks the disk.
  - Measured: median about 120 ms for "berth", 91 to 237 ms for other realistic queries. A one-letter query took about 1.7 s, so the app queries files only from 2 normalized characters.
  - The fallback was OLE DB `Search.CollatorDSO`. It was not needed and is not built.
  - Bounds (`worker.rs`): at most 2 file queries in flight, a 2 s timeout, and a worker that is late finishes alone and its answer is dropped. If the service is missing or slow, the Files group is absent and the log says so.
- **Settings pages**: a French table of 64 `ms-settings:` URIs in `berth-core::search::pages`, each on Microsoft's documented list of URIs. They need no Windows call to be matched, so they are tested without Windows.
- **No index in Berth.** Matching, ranking and the panel's rows are pure and live in `berth-core::search`. Opening a result is the shell's work (`launch.rs`); the calculation result goes to the clipboard (`clipboard.rs`, write only).
- **Alt+Space** through `RegisterHotKey` (`MOD_ALT | MOD_NOREPEAT`), on a thread of its own with a message-only window (`berth-shell::hotkey`). A hotkey belongs to the thread that registered it, so registration, message loop and unregistration share that thread.
  - No keyboard hook. The Windows key alone and Win+S stay with Windows.
  - Alt+Space was free on the owner's machine. The result of the registration is reported, so that a refusal can be shown.

## Consequences

- Without the Windows Search service, or for a file outside the index, there are no files in the results. Applications, settings, calculation and web still work.
- Another application may hold Alt+Space. Réglages › Général then says « Alt+Espace est déjà utilisé par une autre application. » and the « Rechercher » entry of the Berth menu still opens the panel.
- The Windows key still opens Start. Berth does not take it, and the native Start is hidden with the taskbar only if the taskbar is.
- Nothing leaves the machine, except the web row when the user picks it.
- The first read of the Applications folder takes about 3 s in a debug build. Until it ends, the application group is empty.
- A one-letter query shows no files, by design.
- The file index is Windows' own. What it holds or leaves out (excluded folders, a disabled index) is the user's Windows setting, not Berth's.

## Not measured yet

- Opening each kind of app id (desktop shortcut, Store app, URI-like id) through `shell:AppsFolder`.
- The clipboard on the machine.
- Alt+Space with a real key press.

These are part of the acceptance run (task 12).
