//! Closing the app. What the author typed in the last two seconds, and a form she has half filled in, are only in the page. So whoever
//! asks the app to close (the red button, Command-Q, the Dock, the Mac when it logs out), the page answers: it saves and says that the
//! app may close (`confirm_close`), or that something keeps it open (`keep_open`). A page that never answers does not hold the app for
//! ever: after a while she is asked whether to go on waiting.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, CloseRequestApi, Emitter, Manager, RunEvent, Window};
use vivarium_engine::Engine;

use crate::record::gave_up;
use crate::shell::{MAIN_WINDOW, bring_forward};

/// The event that asks the page to save what is unsaved and then answer.
const CLOSE_REQUESTED: &str = "close-requested";
/// How long an answer is waited for before the page is asked again: one that is still loading does not hear the first time.
const EVERY: Duration = Duration::from_secs(1);
/// How many times the page is asked before she is.
const TIMES: usize = 10;
/// How long the last version and the end of the assistants may take once she would not wait for the page.
const LAST_CALL: Duration = Duration::from_secs(5);

/// How a request to close the app ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// Everything is saved.
    Close,
    /// Something keeps the app open: a text that could not be saved, or a form half filled in.
    Stay,
    /// The page did not answer, and she would not wait for it.
    CloseAnyway,
}

/// Who waits for the page's answer, and whether nothing holds the app any more.
#[derive(Default)]
pub(crate) struct Closing {
    allowed: AtomicBool,
    asked: Mutex<Option<Sender<Answer>>>,
    /// macOS itself asked, with a quit or a log-out, and goes on with it when it is told yes or no.
    system: AtomicBool,
}

impl Closing {
    fn asked(&self) -> MutexGuard<'_, Option<Sender<Answer>>> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Closing the main window, with its red button or from the program that drives it, waits for the page.
pub(crate) fn hold(window: &Window, api: &CloseRequestApi) {
    if ask(window.app_handle()) {
        api.prevent_close();
    }
}

/// Quitting the app from outside its window waits for the page too.
pub(crate) fn hold_quits(app: &AppHandle) {
    if !system::hold_quits(app) {
        gave_up("app", "quits-not-held");
    }
}

pub(crate) fn on_run_event(event: &RunEvent) {
    if matches!(event, RunEvent::Exit) {
        vivarium_engine::mark_closed();
    }
}

/// Asks the page whether the app may close, unless it is being asked already. False when nothing holds the app any more.
fn ask(app: &AppHandle) -> bool {
    let closing = app.state::<Closing>();
    if closing.allowed.load(Ordering::SeqCst) {
        return false;
    }
    let mut asked = closing.asked();
    if asked.is_none() {
        let (answer, answers) = mpsc::channel();
        *asked = Some(answer);
        let app = app.clone();
        thread::spawn(move || {
            let answer = wait_for_answer(&answers, EVERY, || ask_page(&app), || give_up(&app));
            carry_out(&app, answer);
        });
    }
    true
}

fn ask_page(app: &AppHandle) {
    if app.emit_to(MAIN_WINDOW, CLOSE_REQUESTED, ()).is_err() {
        gave_up("app", "close-not-asked");
    }
}

/// Asks the page until it answers and, every so many times without an answer, asks her whether to give it up.
fn wait_for_answer(
    answers: &Receiver<Answer>,
    every: Duration,
    mut ask_page: impl FnMut(),
    mut give_up: impl FnMut() -> bool,
) -> Answer {
    loop {
        for _ in 0..TIMES {
            ask_page();
            if let Ok(answer) = answers.recv_timeout(every) {
                return answer;
            }
        }
        let given_up = give_up();
        // The page may have answered while she was asked, and it knows what is unsaved.
        if let Ok(answer) = answers.try_recv() {
            return answer;
        }
        if given_up {
            return Answer::CloseAnyway;
        }
    }
}

/// The page's answer: the app may close, or something keeps it open. With nobody waiting, because she has chosen to close without what
/// a form holds, it is carried out at once.
pub(crate) fn answer(app: &AppHandle, close: bool) {
    let answer = if close { Answer::Close } else { Answer::Stay };
    let waiting = app.state::<Closing>().asked().take();
    if waiting.is_none_or(|waiting| waiting.send(answer).is_err()) {
        carry_out(app, answer);
    }
}

fn carry_out(app: &AppHandle, answer: Answer) {
    let closing = app.state::<Closing>();
    let close = answer != Answer::Stay;
    if answer == Answer::CloseAnyway {
        gave_up("app", "closed-without-waiting");
        last_call(app);
    }
    if close {
        closing.allowed.store(true, Ordering::SeqCst);
    }
    let system = closing.system.swap(false, Ordering::SeqCst);
    if system {
        system::reply(close);
    }
    if !close {
        come_forward(app);
    } else if !system {
        app.exit(0);
    }
}

/// Shows her the main window, which says what keeps the app open: it may be behind Settings, in the Dock or hidden.
fn come_forward(app: &AppHandle) {
    #[cfg(debug_assertions)]
    if crate::debug_window::offscreen() {
        return;
    }
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let _ = app.show();
    if bring_forward(&window).is_err() {
        gave_up("window", "not-shown");
    }
}

/// Records what waits for a version and ends the assistants, without the page and for a few seconds at most.
fn last_call(app: &AppHandle) {
    let engine = Engine::clone(&app.state::<Engine>());
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        engine.shutdown();
        done.send(()).ok();
    });
    if finished.recv_timeout(LAST_CALL).is_err() {
        gave_up("app", "closed-without-the-engine");
    }
}

/// Asks her whether to close without waiting for the page any more, in a window of the system: the page may be what does not answer.
fn give_up(app: &AppHandle) -> bool {
    #[cfg(debug_assertions)]
    if let Some(told) = told() {
        return told;
    }
    come_forward(app);
    let (send, receive) = mpsc::channel();
    let asked = app.run_on_main_thread(move || {
        send.send(system::give_up()).ok();
    });
    asked.is_ok() && receive.recv().unwrap_or(false)
}

/// What a debug build answers instead of asking: `VIVARIUM_DEBUG_SLOW_CLOSE=close` closes, and a window off screen goes on waiting, so that
/// no check puts a window of the system in front of whoever runs it.
#[cfg(debug_assertions)]
fn told() -> Option<bool> {
    let close = std::env::var("VIVARIUM_DEBUG_SLOW_CLOSE").is_ok_and(|told| told == "close");
    (close || crate::debug_window::offscreen()).then_some(close)
}

/// The part of AppKit in it.
mod system {
    use std::sync::OnceLock;
    use std::sync::atomic::Ordering;

    use block2::RcBlock;
    use objc2::runtime::{AnyObject, Imp, Sel};
    use objc2::{MainThreadMarker, sel};
    use objc2_app_kit::{
        NSAlert, NSAlertSecondButtonReturn, NSApplication, NSApplicationTerminateReply,
    };
    use objc2_foundation::{NSOperationQueue, NSString};
    use tauri::{AppHandle, Manager};

    use super::{Closing, ask};

    const SLOW: &str = "Vivarium está tardando en cerrarse";
    const WHY: &str =
        "Puede que aún esté guardando. Si lo cierras ya, podrías perder lo último que has escrito.";
    const WAIT: &str = "Seguir esperando";
    const CLOSE: &str = "Cerrar de todos modos";

    /// The app that macOS asks: the method it calls has no other way to reach it.
    static APP: OnceLock<AppHandle> = OnceLock::new();

    /// Command-Q, the Dock and a log-out all send `terminate:` to the application, which asks its delegate whether it may end. The delegate
    /// the window library gives it has no answer, which is a yes: it gets one here.
    #[allow(unsafe_code)]
    pub(super) fn hold_quits(app: &AppHandle) -> bool {
        let Some(delegate) = MainThreadMarker::new()
            .and_then(|main| NSApplication::sharedApplication(main).delegate())
        else {
            return false;
        };
        let object: &AnyObject = (*delegate).as_ref();
        let class = std::ptr::from_ref(object.class()).cast_mut();
        // SAFETY: the class is the live delegate's, and the implementation has the arguments and the answer of
        // `applicationShouldTerminate:`, as its type encoding says (an unsigned long; the object, the selector and the application).
        let held = unsafe {
            let imp: Imp = std::mem::transmute(
                should_terminate
                    as extern "C-unwind" fn(
                        *mut AnyObject,
                        Sel,
                        *mut AnyObject,
                    ) -> NSApplicationTerminateReply,
            );
            objc2::ffi::class_addMethod(
                class,
                sel!(applicationShouldTerminate:),
                imp,
                c"Q@:@".as_ptr(),
            )
        };
        held.as_bool() && APP.set(app.clone()).is_ok()
    }

    extern "C-unwind" fn should_terminate(
        _delegate: *mut AnyObject,
        _sel: Sel,
        _application: *mut AnyObject,
    ) -> NSApplicationTerminateReply {
        let Some(app) = APP.get() else {
            return NSApplicationTerminateReply::TerminateNow;
        };
        app.state::<Closing>().system.store(true, Ordering::SeqCst);
        if ask(app) {
            NSApplicationTerminateReply::TerminateLater
        } else {
            NSApplicationTerminateReply::TerminateNow
        }
    }

    /// Tells macOS whether the quit it asked about goes on. In a turn of the main thread of its own: ending the app takes a lock that the
    /// window library holds while it runs what `run_on_main_thread` gives it.
    #[allow(unsafe_code)]
    pub(super) fn reply(close: bool) {
        let reply = RcBlock::new(move || {
            if let Some(main) = MainThreadMarker::new() {
                NSApplication::sharedApplication(main).replyToApplicationShouldTerminate(close);
            }
        });
        // SAFETY: the block holds nothing but a bool, and the main queue runs it on the main thread.
        unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&reply) };
    }

    /// Whether she would rather close the app than go on waiting.
    pub(super) fn give_up() -> bool {
        let Some(main) = MainThreadMarker::new() else {
            return false;
        };
        let alert = NSAlert::new(main);
        alert.setMessageText(&NSString::from_str(SLOW));
        alert.setInformativeText(&NSString::from_str(WHY));
        alert.addButtonWithTitle(&NSString::from_str(WAIT));
        alert.addButtonWithTitle(&NSString::from_str(CLOSE));
        alert.runModal() == NSAlertSecondButtonReturn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOON: Duration = Duration::from_millis(1);

    #[test]
    fn a_page_that_was_still_loading_is_asked_again_and_its_answer_is_heard() {
        let (send, answers) = mpsc::channel();
        let mut asked = 0;
        let answer = wait_for_answer(
            &answers,
            SOON,
            || {
                asked += 1;
                if asked == 3 {
                    send.send(Answer::Stay).ok();
                }
            },
            || true,
        );
        assert_eq!((answer, asked), (Answer::Stay, 3));
    }

    #[test]
    fn a_page_that_never_answers_holds_the_app_until_she_would_not_wait() {
        let (_send, answers) = mpsc::channel();
        let (mut asked, mut told) = (0, 0);
        let answer = wait_for_answer(
            &answers,
            SOON,
            || asked += 1,
            || {
                told += 1;
                told == 2
            },
        );
        assert_eq!((answer, asked), (Answer::CloseAnyway, 2 * TIMES));
    }

    #[test]
    fn what_the_page_answers_while_she_is_asked_goes_before_what_she_says() {
        let (send, answers) = mpsc::channel();
        let answer = wait_for_answer(&answers, SOON, || (), || send.send(Answer::Stay).is_ok());
        assert_eq!(answer, Answer::Stay);
    }
}
