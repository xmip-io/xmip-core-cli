//! Ctrl+C, the operator's to end a follow with: once asked for, it raises
//! the stop the follow waits on, waking it at once, and the process ends
//! cleanly after it, its audit record written; without it the process dies
//! mid-line.
//!
//! In `src/system/`, the one folder of this crate that may hold unsafe
//! code: the handler is the operating system's to call.
#![expect(
    unsafe_code,
    reason = "Ctrl+C is the operating system's to hand over: a handler is installed by its call, \
              one unsafe operation with its SAFETY line"
)]

use std::sync::{Arc, LazyLock, Once};

use xcore::wake::Revision;

/// Raised once Ctrl+C was pressed.
static INTERRUPTED: LazyLock<Arc<Revision>> = LazyLock::new(Arc::default);

/// The stop Ctrl+C raises, its handler installed the first time it is
/// asked for. Where the system takes no handler, Ctrl+C ends the process at
/// once, as it would without one.
pub fn stop() -> &'static Arc<Revision> {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(install);
    &INTERRUPTED
}

cfg_select! {
    windows => {
        fn install() {
            use windows_sys::Win32::Foundation::{FALSE, TRUE};
            use windows_sys::Win32::System::Console::{
                CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler,
            };
            use windows_sys::core::BOOL;

            // Called on a thread the system starts for it, never inside
            // another thread's work: it may take the stop's lock.
            unsafe extern "system" fn handled(event: u32) -> BOOL {
                if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT {
                    INTERRUPTED.raise();
                    TRUE
                } else {
                    FALSE
                }
            }

            // SAFETY: `handled` is a plain function with the signature the
            // call takes, and it only raises a revision, which panics on
            // nothing. A console that takes no handler answers FALSE, and
            // Ctrl+C ends the process as it would without one.
            unsafe { SetConsoleCtrlHandler(Some(handled), TRUE) };
        }
    }
    unix => {
        use std::os::fd::OwnedFd;
        use std::sync::OnceLock;

        use nix::errno::Errno;

        /// The end of the pipe the handler writes one byte to: a write is
        /// async-signal-safe, where taking the stop's lock is not.
        static TOLD: OnceLock<OwnedFd> = OnceLock::new();

        fn install() {
            use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction};

            extern "C" fn handled(_: nix::libc::c_int) {
                if let Some(told) = TOLD.get() {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "a pipe already holding a byte has woken the stop's thread: \
                                  a full or failed write loses nothing"
                    )]
                    let _ = nix::unistd::write(told, &[1]);
                }
            }

            // The handler is installed only where the thread that raises the
            // stop runs: else Ctrl+C ends the process at once, as it would
            // without one.
            let Ok((heard, told)) = nix::unistd::pipe() else {
                return;
            };
            let raising = std::thread::Builder::new()
                .name("xmip-interrupt".to_string())
                .spawn(move || {
                    let mut byte = [0];
                    loop {
                        match nix::unistd::read(&heard, &mut byte) {
                            Err(Errno::EINTR) => {}
                            Ok(0) | Err(_) => return,
                            Ok(_) => {
                                INTERRUPTED.raise();
                            }
                        }
                    }
                });
            if raising.is_err() || TOLD.set(told).is_err() {
                return;
            }

            let action = SigAction::new(
                SigHandler::Handler(handled),
                SaFlags::SA_RESTART,
                SigSet::empty(),
            );
            // SAFETY: the handler only writes one byte to a pipe, which is
            // async-signal-safe.
            let installed = unsafe { sigaction(Signal::SIGINT, &action) };
            #[expect(
                clippy::let_underscore_must_use,
                reason = "a system that takes no handler leaves Ctrl+C as it was: the process \
                          ends at once, as it would without one, and the follow has nothing to do"
            )]
            let _ = installed;
        }
    }
    _ => {
        fn install() {}
    }
}
