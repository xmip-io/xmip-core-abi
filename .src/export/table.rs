//! The entries of a unit's table: what the host calls, each answered by the
//! unit and never unwinding into the host.

use super::{
    Call, Content, Context, FAILED, Output, Sink, State, TRAIT_MAJOR, TRAIT_MINOR, Unit, failed,
    status,
};
use crate::ffi::{ContentContext, ContentSink, PromotionSink, Reader, Str, VtableHeader};
use crate::guarded;
use core::ffi::c_void;
use std::cell::Cell;

pub(super) fn header() -> VtableHeader {
    VtableHeader {
        trait_major: TRAIT_MAJOR,
        trait_minor: TRAIT_MINOR,
        configure: Some(configure),
        start: Some(lifecycle),
        stop: Some(lifecycle),
    }
}

/// The text lent in `lent`, copied.
///
/// # Safety
/// `lent` is what the host lent for the call it is read in.
pub(super) unsafe fn text(lent: Str<'_>) -> String {
    if lent.ptr.is_null() || lent.len == 0 {
        return String::new();
    }
    // SAFETY: the caller's promise: `ptr..ptr + len` is readable now.
    String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(lent.ptr, lent.len) }).into_owned()
}

unsafe extern "C" fn configure(_: *mut c_void, _: Str<'_>) -> i32 {
    status::OK
}

unsafe extern "C" fn lifecycle(_: *mut c_void) -> i32 {
    status::OK
}

pub(super) unsafe extern "C" fn last_error(_: *mut c_void) -> Str<'static> {
    FAILED.with_borrow(|said| {
        let lent = Str::new(said);
        let mut kept = Str::empty();
        // The text stays where it is until the next call that fails on this
        // thread, which is as long as the header lends it.
        kept.ptr = lent.ptr;
        kept.len = lent.len;
        kept
    })
}

pub(super) unsafe extern "C" fn destroy<U>(state: *mut c_void) {
    if !state.is_null() {
        // SAFETY: state is the one `create` made, given back once.
        drop(unsafe { Box::from_raw(state.cast::<State<U>>()) });
    }
}

pub(super) unsafe extern "C" fn open<U: Unit>(
    _: *mut c_void,
    stage: Str<'_>,
    settings: Str<'_>,
    out_step: *mut *mut c_void,
) -> i32 {
    guarded(status::PANIC, || {
        if out_step.is_null() {
            return status::INVALID;
        }
        // SAFETY: lent for this call, and copied.
        let stage = unsafe { text(stage) };
        // SAFETY: as `stage`.
        let settings = unsafe { text(settings) };
        match U::open(&stage, &settings) {
            Ok(unit) => {
                // SAFETY: the host's live local, written once.
                unsafe { *out_step = Box::into_raw(Box::new(unit)).cast() };
                status::OK
            }
            Err(why) => failed(status::CONTRACT, why),
        }
    })
}

pub(super) unsafe extern "C" fn release<U: Unit>(_: *mut c_void, step: *mut c_void) {
    if !step.is_null() {
        // SAFETY: step is the one `open` made, given back once.
        let unit = unsafe { Box::from_raw(step.cast::<U>()) };
        guarded((), || drop(unit));
    }
}

pub(super) unsafe extern "C" fn promote<U: Unit>(
    _: *mut c_void,
    step: *mut c_void,
    content: *const Reader,
    sink: *const PromotionSink,
) -> i32 {
    // SAFETY: the one `open` made, not yet released, or null.
    let step = unsafe { step.cast::<U>().as_ref() };
    // SAFETY: the host's, null or live for this call.
    let content = unsafe { content.as_ref() };
    // SAFETY: as `content`.
    let sink = unsafe { sink.as_ref() };
    let (Some(unit), Some(content), Some(sink)) = (step, content, sink) else {
        return status::INVALID;
    };
    called(unit, content, None, Sink::Promotion(sink))
}

pub(super) unsafe extern "C" fn apply<U: Unit>(
    _: *mut c_void,
    step: *mut c_void,
    values: *const ContentContext,
    content: *const Reader,
    sink: *const ContentSink,
) -> i32 {
    // SAFETY: the one `open` made, not yet released, or null.
    let step = unsafe { step.cast::<U>().as_ref() };
    // SAFETY: the host's, null or live for this call.
    let content = unsafe { content.as_ref() };
    // SAFETY: as `content`.
    let sink = unsafe { sink.as_ref() };
    let (Some(unit), Some(content), Some(sink)) = (step, content, sink) else {
        return status::INVALID;
    };
    // SAFETY: as above.
    let values = unsafe { values.as_ref() };
    called(unit, content, values, Sink::Content(sink))
}

fn called<U: Unit>(
    unit: &U,
    content: &Reader,
    values: Option<&ContentContext>,
    sink: Sink<'_>,
) -> i32 {
    guarded(status::PANIC, || {
        let mut call = Call {
            content: Content(content),
            context: Context(values),
            output: Output {
                sink,
                refused: Cell::new(None),
            },
        };
        let done = unit.apply(&mut call);
        match (call.output.refused.get(), done) {
            (Some(refused), _) => failed(refused, "the node refused what the unit made".into()),
            (None, Ok(())) => status::OK,
            (None, Err(why)) => failed(status::MALFORMED, why),
        }
    })
}
