//! Ends the renderer process of an external widget's view that is stuck.
//!
//! Taking the frame out of its page is not enough: its process went on using the processor
//! (trial of 2026-12-30, `docs/recette/`). WebView2 lists the processes of an environment
//! with the frames each one runs; only a renderer that runs nothing but the widget's frames
//! is ended ([`berth_core::external::frames::only_of`]), never one that hosts a page of
//! Berth, nor one that runs them for other tiles alone
//! ([`berth_core::external::frames::some_in`]). An id may have passed to another process since
//! the list: the process is checked again once open ([`berth_core::external::frames::is_the_one_listed`]).
//! Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2environment13>,
//! <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2processextendedinfo>

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;

use berth_core::external::frames::{is_the_one_listed, only_of, runs, some_in};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, ICoreWebView2Environment13, ICoreWebView2FrameInfo,
    ICoreWebView2FrameInfo2, ICoreWebView2ProcessExtendedInfo,
    ICoreWebView2ProcessExtendedInfoCollection, ICoreWebView2_2, COREWEBVIEW2_PROCESS_KIND,
    COREWEBVIEW2_PROCESS_KIND_RENDERER,
};
use webview2_com::{take_pwstr, GetProcessExtendedInfosCompletedHandler};
use windows::core::{Interface, BOOL, PWSTR};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

use crate::process::{creation_time, opened_image_path};

/// Longest wait for an ended process to be gone, in milliseconds.
const GONE_WITHIN_MS: u32 = 2_000;
/// The executable of every process of WebView2.
const IMAGE: &str = "msedgewebview2.exe";

/// What became of the processes chosen to be ended.
#[derive(Debug, Default)]
pub struct Stopped {
    /// How many are gone.
    pub gone: u32,
    /// How many were left alone: their id had passed to another process.
    pub spared: u32,
    /// Why the others were not ended.
    pub failures: Vec<io::Error>,
}

/// Ends the renderer processes whose frames all belong to the widget served at `origin`
/// (scheme and host, without a final slash), one of them at least in the page of `controller`,
/// then calls `done` with what became of them, on a thread of its own or on the caller's. One
/// that resists does not keep the others.
///
/// Call it on the thread that owns the view of `controller`, while the widget's frame is
/// still in its page: a process without a frame cannot be told from another, and is left
/// alone. It returns at once: WebView2 answers on that same thread, which waiting would block.
/// `done` is dropped without a call when WebView2 never answers.
///
/// # Errors
///
/// When the WebView2 runtime has no `ICoreWebView2Environment13` (before 120) or refuses the
/// question; `done` is not called then.
pub fn stop_frame_process(
    controller: &ICoreWebView2Controller,
    origin: &str,
    done: impl FnOnce(io::Result<Stopped>) + Send + 'static,
) -> io::Result<()> {
    let origin = origin.to_owned();
    stop(
        controller,
        move |page, frames| only_of(&origin, frames) && some_in(page, frames),
        done,
    )
}

/// Ends the renderer process that runs the page of `controller`, with every page and frame it
/// shares it with, then calls `done` as [`stop_frame_process`] does, which says when to call it.
/// For a page that no longer answers: nothing else unblocks it.
///
/// # Errors
///
/// As [`stop_frame_process`].
pub fn stop_page_process(
    controller: &ICoreWebView2Controller,
    done: impl FnOnce(io::Result<Stopped>) + Send + 'static,
) -> io::Result<()> {
    stop(controller, runs, done)
}

/// Ends the renderers that `takes` accepts, given the address of the page of `controller` and
/// their frames.
fn stop(
    controller: &ICoreWebView2Controller,
    takes: impl Fn(&str, &[Vec<String>]) -> bool + 'static,
    done: impl FnOnce(io::Result<Stopped>) + Send + 'static,
) -> io::Result<()> {
    // SAFETY: COM calls on a live controller that the caller holds, on its thread.
    let (view, page) = unsafe {
        let view: ICoreWebView2_2 = controller.CoreWebView2()?.cast()?;
        let mut page = PWSTR::null();
        view.Source(&mut page)?;
        (view, take_pwstr(page))
    };
    let asked_at = now();
    let answered = GetProcessExtendedInfosCompletedHandler::create(Box::new(
        move |asked: windows::core::Result<()>, processes| {
            let chosen = asked.and_then(|()| {
                processes.map_or(Ok(Vec::new()), |all| {
                    renderers_of(&all, |frames| takes(&page, frames))
                })
            });
            match chosen {
                Ok(pids) if !pids.is_empty() => {
                    let (ended, stopped) = end_all(&pids, IMAGE, asked_at);
                    // Off this thread, which is the main one. Without a thread, `done` is dropped.
                    let _ = thread::Builder::new()
                        .name("berth-shell-view-end".into())
                        .spawn(move || {
                            done(Ok(Stopped {
                                gone: gone(&ended),
                                ..stopped
                            }))
                        });
                }
                chosen => done(chosen.map(|_| Stopped::default()).map_err(io::Error::from)),
            }
            Ok(())
        },
    ));
    // SAFETY: as above; the handler is kept alive by WebView2 until it has answered.
    unsafe {
        let environment: ICoreWebView2Environment13 = view.Environment()?.cast()?;
        environment.GetProcessExtendedInfos(&answered)?;
    }
    Ok(())
}

/// The ids of the renderers of `processes` whose frames `takes` accepts.
fn renderers_of(
    processes: &ICoreWebView2ProcessExtendedInfoCollection,
    takes: impl Fn(&[Vec<String>]) -> bool,
) -> windows::core::Result<Vec<u32>> {
    let mut count = 0;
    // SAFETY: a COM call on a live object, with a valid out-pointer.
    unsafe { processes.Count(&mut count)? };
    let mut found = Vec::new();
    for index in 0..count {
        // SAFETY: as above; `index` is below the count.
        let process = unsafe { processes.GetValueAtIndex(index)? };
        // One that cannot be read may host anything: it is left alone.
        if let Ok(Some((pid, frames))) = renderer(&process) {
            if takes(&frames) {
                found.push(pid);
            }
        }
    }
    Ok(found)
}

/// The id of `process` and the addresses of its frames, each with its parents'; `None` when
/// it is not a renderer.
fn renderer(
    process: &ICoreWebView2ProcessExtendedInfo,
) -> windows::core::Result<Option<(u32, Vec<Vec<String>>)>> {
    let (mut kind, mut pid) = (COREWEBVIEW2_PROCESS_KIND::default(), 0);
    // SAFETY: COM calls on live objects, with valid out-pointers owned by this frame.
    let all = unsafe {
        let info = process.ProcessInfo()?;
        info.Kind(&mut kind)?;
        info.ProcessId(&mut pid)?;
        if kind != COREWEBVIEW2_PROCESS_KIND_RENDERER {
            return Ok(None);
        }
        process.AssociatedFrameInfos()?
    };
    let mut frames = Vec::new();
    let mut more = BOOL::default();
    // SAFETY: as above; the iterator is read only while it has a current item. It does not keep
    // its collection alive: `all` must outlive it, or reading it crashes Berth (WebView2 158).
    unsafe {
        let each = all.GetIterator()?;
        each.HasCurrent(&mut more)?;
        while more.as_bool() {
            frames.push(sources(each.GetCurrent()?)?);
            each.MoveNext(&mut more)?;
        }
    }
    Ok(u32::try_from(pid).ok().map(|pid| (pid, frames)))
}

/// The address of `frame`'s document, then its parents'.
fn sources(frame: ICoreWebView2FrameInfo) -> windows::core::Result<Vec<String>> {
    let mut sources = Vec::new();
    let mut next = Some(frame);
    while let Some(frame) = next {
        let mut source = PWSTR::null();
        // SAFETY: a COM call on a live object; `take_pwstr` frees the string it returned.
        unsafe { frame.Source(&mut source)? };
        sources.push(take_pwstr(source));
        // The main frame has no parent, which reads as an error. A true error only shortens
        // the list, so that the process is less likely to be ended.
        // SAFETY: a COM call on a live object.
        next = unsafe { frame.cast::<ICoreWebView2FrameInfo2>()?.ParentFrameInfo() }.ok();
    }
    Ok(sources)
}

/// Asks Windows to end each of `pids`, listed after `asked_at` as processes of the executable
/// `image`. Returns those ended, still open to see them go, and what became of the others.
fn end_all(pids: &[u32], image: &str, asked_at: u64) -> (Vec<OwnedHandle>, Stopped) {
    let (mut ended, mut stopped) = (Vec::new(), Stopped::default());
    for &pid in pids {
        match end(pid, image, asked_at) {
            Ok(Some(process)) => ended.push(process),
            Ok(None) => stopped.spared += 1,
            Err(e) => stopped.failures.push(e),
        }
    }
    (ended, stopped)
}

/// Asks Windows to end process `pid` if it still is the one listed; `None` when it is not.
fn end(pid: u32, image: &str, asked_at: u64) -> io::Result<Option<OwnedHandle>> {
    let rights = PROCESS_TERMINATE | PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
    // SAFETY: a plain call; the handle is owned by `process` alone, which closes it once.
    let process = unsafe { OwnedHandle::from_raw_handle(OpenProcess(rights, false, pid)?.0) };
    let handle = HANDLE(process.as_raw_handle());
    // The id may have passed to another process since the list. From here on the handle names
    // one process whatever happens to its id, so what is checked is what is ended.
    let path = opened_image_path(handle).ok_or_else(|| io::Error::other("no image path"))?;
    if !is_the_one_listed(image, &path, creation_time(handle)?, asked_at) {
        return Ok(None);
    }
    // SAFETY: a live handle opened with the right to terminate.
    unsafe { TerminateProcess(handle, 1)? };
    Ok(Some(process))
}

/// The time now, on the clock and in the unit of [`creation_time`].
fn now() -> u64 {
    // SAFETY: a call without arguments.
    let now = unsafe { GetSystemTimeAsFileTime() };
    (u64::from(now.dwHighDateTime) << 32) | u64::from(now.dwLowDateTime)
}

/// How many of `ended` are gone, after waiting for each.
fn gone(ended: &[OwnedHandle]) -> u32 {
    let is_gone = |process: &&OwnedHandle| {
        // SAFETY: a live handle opened with SYNCHRONIZE.
        let waited =
            unsafe { WaitForSingleObject(HANDLE(process.as_raw_handle()), GONE_WITHIN_MS) };
        waited == WAIT_OBJECT_0
    };
    ended.iter().filter(is_gone).count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2FrameInfoCollection, ICoreWebView2FrameInfoCollectionIterator,
        ICoreWebView2FrameInfoCollectionIterator_Impl, ICoreWebView2FrameInfoCollection_Impl,
        ICoreWebView2ProcessExtendedInfo_Impl, ICoreWebView2ProcessInfo,
        ICoreWebView2ProcessInfo_Impl,
    };
    use windows::core::{implement, Result};
    use windows::Win32::Foundation::E_FAIL;

    /// A renderer without a frame, whose iterator fails once its collection is gone, where
    /// WebView2's reads freed memory.
    #[implement(ICoreWebView2ProcessExtendedInfo, ICoreWebView2ProcessInfo)]
    struct Renderer;

    impl ICoreWebView2ProcessExtendedInfo_Impl for Renderer_Impl {
        fn ProcessInfo(&self) -> Result<ICoreWebView2ProcessInfo> {
            Ok(Renderer.into())
        }
        fn AssociatedFrameInfos(&self) -> Result<ICoreWebView2FrameInfoCollection> {
            Ok(Frames(Arc::new(AtomicBool::new(true))).into())
        }
    }

    impl ICoreWebView2ProcessInfo_Impl for Renderer_Impl {
        fn ProcessId(&self, value: *mut i32) -> Result<()> {
            // SAFETY: the caller's out-pointer.
            unsafe { *value = 7 };
            Ok(())
        }
        fn Kind(&self, kind: *mut COREWEBVIEW2_PROCESS_KIND) -> Result<()> {
            // SAFETY: the caller's out-pointer.
            unsafe { *kind = COREWEBVIEW2_PROCESS_KIND_RENDERER };
            Ok(())
        }
    }

    /// The collection: holds whether it lives.
    #[implement(ICoreWebView2FrameInfoCollection)]
    struct Frames(Arc<AtomicBool>);

    impl Drop for Frames {
        fn drop(&mut self) {
            self.0.store(false, Ordering::SeqCst);
        }
    }

    impl ICoreWebView2FrameInfoCollection_Impl for Frames_Impl {
        fn GetIterator(&self) -> Result<ICoreWebView2FrameInfoCollectionIterator> {
            Ok(Each(self.0.clone()).into())
        }
    }

    #[implement(ICoreWebView2FrameInfoCollectionIterator)]
    struct Each(Arc<AtomicBool>);

    impl ICoreWebView2FrameInfoCollectionIterator_Impl for Each_Impl {
        fn HasCurrent(&self, value: *mut BOOL) -> Result<()> {
            // SAFETY: the caller's out-pointer.
            unsafe { *value = false.into() };
            self.0
                .load(Ordering::SeqCst)
                .then_some(())
                .ok_or(E_FAIL.into())
        }
        fn GetCurrent(&self) -> Result<ICoreWebView2FrameInfo> {
            Err(E_FAIL.into())
        }
        fn MoveNext(&self, _: *mut BOOL) -> Result<()> {
            Err(E_FAIL.into())
        }
    }

    #[test]
    fn the_frames_of_a_renderer_live_while_they_are_read() {
        assert_eq!(renderer(&Renderer.into()).unwrap(), Some((7, Vec::new())));
    }

    /// A process that waits until it is ended.
    fn waiting() -> Child {
        Command::new("cmd")
            .args(["/C", "pause"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    }

    /// The idle process, which `OpenProcess` refuses.
    const NOBODY: u32 = 0;

    #[test]
    fn a_process_that_cannot_be_opened_does_not_keep_the_next_one() {
        let mut child = waiting();
        let (ended, stopped) = end_all(&[NOBODY, child.id()], "cmd.exe", u64::MAX);
        assert_eq!((gone(&ended), stopped.failures.len()), (1, 1));
        assert!(!child.wait().unwrap().success());
    }

    #[test]
    fn a_process_that_is_not_the_one_listed_is_spared() {
        let mut child = waiting();
        let started = creation_time(HANDLE(child.as_raw_handle())).unwrap();
        for (image, asked_at) in [(IMAGE, u64::MAX), ("cmd.exe", started)] {
            let (ended, stopped) = end_all(&[child.id()], image, asked_at);
            assert_eq!((ended.len(), stopped.spared), (0, 1));
            assert!(child.try_wait().unwrap().is_none());
        }
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
