//! Ends the renderer process of an external widget's view that is stuck.
//!
//! Taking the frame out of its page is not enough: its process went on using the processor
//! (trial of 2026-12-30, `docs/recette/`). WebView2 lists the processes of an environment
//! with the frames each one runs; only a renderer that runs nothing but the widget's frames
//! is ended ([`berth_core::external::frames::only_of`]), never one that hosts a page of
//! Berth.
//! Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2environment13>,
//! <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2processextendedinfo>

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;

use berth_core::external::frames::only_of;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, ICoreWebView2Environment13, ICoreWebView2FrameInfo,
    ICoreWebView2FrameInfo2, ICoreWebView2ProcessExtendedInfo,
    ICoreWebView2ProcessExtendedInfoCollection, ICoreWebView2_2, COREWEBVIEW2_PROCESS_KIND,
    COREWEBVIEW2_PROCESS_KIND_RENDERER,
};
use webview2_com::{take_pwstr, GetProcessExtendedInfosCompletedHandler};
use windows::core::{Interface, BOOL, PWSTR};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

/// Longest wait for an ended process to be gone, in milliseconds.
const GONE_WITHIN_MS: u32 = 2_000;

/// Ends the renderer processes whose frames all belong to the widget served at `origin`
/// (scheme and host, without a final slash), then calls `done` with how many are gone, on a
/// thread of its own or on the caller's.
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
    done: impl FnOnce(io::Result<u32>) + Send + 'static,
) -> io::Result<()> {
    let origin = origin.to_owned();
    let answered = GetProcessExtendedInfosCompletedHandler::create(Box::new(
        move |asked: windows::core::Result<()>, processes| {
            let ended = asked
                .and_then(|()| processes.map_or(Ok(Vec::new()), |all| renderers_of(&all, &origin)))
                .map_err(io::Error::from)
                .and_then(|pids| pids.into_iter().map(end).collect::<io::Result<Vec<_>>>());
            match ended {
                Ok(ended) if !ended.is_empty() => {
                    // Off this thread, which is the main one. Without a thread, `done` is dropped.
                    let _ = thread::Builder::new()
                        .name("berth-shell-view-end".into())
                        .spawn(move || done(Ok(gone(&ended))));
                }
                ended => done(ended.map(|_| 0)),
            }
            Ok(())
        },
    ));
    // SAFETY: COM calls on a live controller that the caller holds, on its thread; the
    // handler is kept alive by WebView2 until it has answered.
    unsafe {
        let view: ICoreWebView2_2 = controller.CoreWebView2()?.cast()?;
        let environment: ICoreWebView2Environment13 = view.Environment()?.cast()?;
        environment.GetProcessExtendedInfos(&answered)?;
    }
    Ok(())
}

/// The ids of the renderers of `processes` that run frames of `origin` and nothing else.
fn renderers_of(
    processes: &ICoreWebView2ProcessExtendedInfoCollection,
    origin: &str,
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
            if only_of(origin, &frames) {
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
    let each = unsafe {
        let info = process.ProcessInfo()?;
        info.Kind(&mut kind)?;
        info.ProcessId(&mut pid)?;
        if kind != COREWEBVIEW2_PROCESS_KIND_RENDERER {
            return Ok(None);
        }
        process.AssociatedFrameInfos()?.GetIterator()?
    };
    let mut frames = Vec::new();
    let mut more = BOOL::default();
    // SAFETY: as above; the iterator is read only while it has a current item.
    unsafe {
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

/// Asks Windows to end process `pid`, and keeps it open to see it go.
fn end(pid: u32) -> io::Result<OwnedHandle> {
    // SAFETY: plain calls; the handle is owned by `process` and closed once. The id is the
    // one WebView2 just gave, whose browser process still holds the process open.
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid)?;
        let process = OwnedHandle::from_raw_handle(handle.0);
        TerminateProcess(handle, 1)?;
        Ok(process)
    }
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

    #[test]
    fn an_ended_process_is_gone() {
        let mut child = std::process::Command::new("cmd")
            .args(["/C", "pause"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let ended = end(child.id()).unwrap();
        assert_eq!(gone(&[ended]), 1);
        assert!(!child.wait().unwrap().success());
    }
}
