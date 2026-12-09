//! Specification section 6: no panic crosses the boundary, either way.
//!
//! Every function a Rust library exports through the C boundary, and every
//! callback a Rust host puts in a table it hands a module, runs its body
//! through [`guarded`] at its outermost frame. A panic is caught there and
//! the function answers what its type says a failure with: `XMIP_E_PANIC`
//! for a status. Rust aborts the whole process where a panic reaches an
//! `extern "C"` frame, and the process is a PowerShell session, a GUI or a
//! node carrying other people's messages, so the guard is here once and
//! every export calls it.
//!
//! A panic is a defect, never an outcome (rust-style.md section 7c), so what
//! it said is read and told on standard error, `FAILED: <what>: <why>` as
//! `xcore::told` tells a failure, never dropped unread. This crate is
//! Apache-2.0 for the third parties who build against it and takes nothing
//! from `xmip-core`, so it reads the payload itself.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// `call` run so that no panic unwinds out of it: its answer, or
/// `panicked` where it panicked — `status::PANIC` for a function answering
/// a status, terminal by section 6, so its caller destroys what answered it.
/// What the panic said is told on standard error.
///
/// `call` is asserted unwind-safe: whatever it touched is the instance
/// section 6 declares unusable once it has panicked.
#[expect(
    clippy::print_stderr,
    reason = "a panic at the C boundary is told on the standard error a service's manager \
              keeps, as xcore::told tells a failure, which this crate does not depend on"
)]
pub fn guarded<T>(panicked: T, call: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(call)).unwrap_or_else(|thrown| {
        eprintln!(
            "FAILED: a call across the C boundary panicked: {}",
            said(thrown.as_ref())
        );
        panicked
    })
}

/// What a caught panic said: its message where it was text, and that it said
/// nothing readable otherwise.
#[must_use]
pub fn said(thrown: &(dyn Any + Send)) -> String {
    thrown
        .downcast_ref::<&str>()
        .map(|said| (*said).to_string())
        .or_else(|| thrown.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "it said nothing readable".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::status;

    #[test]
    fn a_call_that_answers_is_answered_and_one_that_panics_answers_panic() {
        assert_eq!(guarded(status::PANIC, || status::OK), status::OK);
        assert_eq!(
            guarded(status::PANIC, || -> i32 { panic!("a defect") }),
            status::PANIC
        );
        assert!(!guarded(false, || -> bool { panic!("a defect") }));
    }

    #[test]
    fn a_panic_is_read_whatever_it_threw() {
        let thrown = catch_unwind(|| panic!("a defect at {}", 7)).expect_err("it panics");
        assert_eq!(said(thrown.as_ref()), "a defect at 7");

        let thrown = catch_unwind(|| std::panic::panic_any(7_u8)).expect_err("it panics");
        assert_eq!(said(thrown.as_ref()), "it said nothing readable");
    }
}
