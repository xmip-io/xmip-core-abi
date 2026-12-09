//! The wire form of the boundary: `#[repr(C)]` mirrors of `include/xmip_module.h`.
//!
//! ADR-0012 clause 1: the header is normative and this is not. Every layout,
//! name and number below follows the header, less the `Xmip` prefix where the
//! crate already supplies it — and where the two ever disagree, the header is
//! right and this is a defect. `ffi` because that is the recognized standard
//! name for exactly this layer, the same rule ADR-0011 applies to protocol
//! names.
//!
//! Declarations only. Nothing here dereferences a pointer, so nothing here is
//! `unsafe` — the workspace's `deny(unsafe_code)` stands untouched. The one
//! place that legitimately crosses the boundary in this repository is the
//! conformance fixture in `examples/`, which lowers the lint at the top of the
//! file with its reason.
//!
//! What a pointer here borrows carries its lifetime, so the side that reads
//! it holds the borrow to what the header promises: a [`Str`] or a
//! [`Slice`] passed to a call is good for that call, and what a struct
//! lends is good for as long as the struct's lifetime says.

use core::marker::PhantomData;

mod vtable;

pub use vtable::{
    ContractVtable, DIR_RECEIVE, DIR_SEND, DeliverySink, Diagnostic, PromoteVtable, PromotionSink,
    TransportVtable, VtableHeader, WorkProcessVtable, value_kind,
};

/// Header section 3. `i32`, because that is what crosses the boundary.
pub mod status {
    pub const OK: i32 = 0;

    // Caller error. The call was wrong; repeating it unchanged will fail again.
    pub const INVALID: i32 = -1;
    pub const UNSUPPORTED: i32 = -2;
    pub const STATE: i32 = -3;
    pub const NOT_FOUND: i32 = -4;

    // Data. The input is at fault, not the caller and not the environment.
    pub const MALFORMED: i32 = -10;
    pub const CONTRACT: i32 = -11;
    pub const TRUNCATED: i32 = -12;

    // Environment.
    pub const IO: i32 = -20;
    pub const TIMEOUT: i32 = -21;
    pub const UNAVAILABLE: i32 = -22;
    pub const AUTH: i32 = -23;
    pub const CAPACITY: i32 = -24;

    // Control.
    pub const CANCELLED: i32 = -30;
    pub const AGAIN: i32 = -31;

    // Terminal. The module instance is unusable and must be destroyed.
    pub const INTERNAL: i32 = -40;
    pub const PANIC: i32 = -41;

    /// `XMIP_IS_RETRYABLE`. A property of the code, not of the call site.
    #[must_use]
    pub const fn is_retryable(code: i32) -> bool {
        matches!(code, TIMEOUT | UNAVAILABLE | CAPACITY | AGAIN)
    }

    /// `XMIP_IS_TERMINAL`. The instance is finished and must be destroyed.
    #[must_use]
    pub const fn is_terminal(code: i32) -> bool {
        matches!(code, INTERNAL | PANIC)
    }
}

/// A borrowed byte range. Header section 2: never owned by the receiver,
/// never null-terminated, valid only for the duration of the call it was
/// passed to. `ptr` may be null only when `len` is 0.
///
/// `'a` is that borrow: a function the boundary calls takes a `Slice<'_>`,
/// whose lifetime is the call's, so what it reads out of one cannot outlive
/// the call without the compiler refusing it (the Nomicon, *Unbounded
/// lifetimes*). The marker has no size; the layout is the header's.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Slice<'a> {
    pub ptr: *const u8,
    pub len: usize,
    borrowed: PhantomData<&'a [u8]>,
}

impl<'a> Slice<'a> {
    /// A borrow of `bytes`, for as long as they are.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            ptr: bytes.as_ptr(),
            len: bytes.len(),
            borrowed: PhantomData,
        }
    }

    /// The empty range, which the header permits as `{ NULL, 0 }`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
            borrowed: PhantomData,
        }
    }
}

/// A borrowed UTF-8 string; a [`Slice`] whose producer guarantees valid
/// UTF-8. `typedef XmipSlice XmipStr` in the header, a distinct type here
/// because Rust can afford the distinction the typedef could not. `'a` is
/// the borrow, as [`Slice`]'s is.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Str<'a> {
    pub ptr: *const u8,
    pub len: usize,
    borrowed: PhantomData<&'a str>,
}

impl<'a> Str<'a> {
    /// A borrow of `text`, for as long as it is: `'static` for a
    /// descriptor's names, the case where the "valid only for the call"
    /// rule is satisfied trivially.
    #[must_use]
    pub const fn new(text: &'a str) -> Self {
        Self {
            ptr: text.as_ptr(),
            len: text.len(),
            borrowed: PhantomData,
        }
    }

    /// The empty string, which the header permits as `{ NULL, 0 }`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
            borrowed: PhantomData,
        }
    }

    /// The same borrow, as its bytes.
    #[must_use]
    pub const fn as_slice(self) -> Slice<'a> {
        Slice {
            ptr: self.ptr,
            len: self.len,
            borrowed: PhantomData,
        }
    }
}

/// Header section 4: what the module says it is, in wire form. The idiomatic
/// form is [`crate::descriptor::ModuleDescriptor`]; this is the one that
/// crosses. `'a` is how long the module lends its names: the instance they
/// describe.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WireDescriptor<'a> {
    pub abi_version: u32,
    pub provider: Str<'a>,
    pub module: Str<'a>,
    pub standard: Str<'a>,
    pub trait_major: u32,
    pub trait_minor: u32,
    pub module_major: u32,
    pub module_minor: u32,
    pub module_patch: u32,
}

/// Header section 6: what a module may call back into. Deliberately small —
/// no allocator, no thread pool, no clock, no configuration store. `'a` is
/// how long what `journey_id` answers is good for.
#[repr(C)]
#[derive(Debug)]
pub struct Host<'a> {
    pub abi_version: u32,
    pub ctx: *mut core::ffi::c_void,
    pub log: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            level: i32,
            target: Str<'_>,
            message: Str<'_>,
        ),
    >,
    pub cancelled: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void) -> i32>,
    pub journey_id: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void) -> Str<'a>>,
}

/// Header section 7: the module handle the entrypoint fills. `'a` is how
/// long what the instance lends is good for: its names for its life, the
/// text `last_error` answers until the next call on it.
#[repr(C)]
#[derive(Debug)]
pub struct Module<'a> {
    pub descriptor: WireDescriptor<'a>,
    pub state: *mut core::ffi::c_void,
    pub vtable: *const core::ffi::c_void,
    pub last_error: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> Str<'a>>,
    pub destroy: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void)>,
}

/// `XmipCreateModuleFn`: the one exported symbol's signature, named
/// [`crate::XMIP_ENTRYPOINT`].
pub type CreateModuleFn = unsafe extern "C" fn(host: *const Host<'_>, out: *mut Module<'_>) -> i32;

/// An owned byte buffer crossing the boundary. Header section 2:
/// released by calling the function it carries — never `free()`, never the
/// receiver's allocator, because no allocator is shared across the boundary
/// (specification section 4, the rule with no exceptions).
#[repr(C)]
#[derive(Debug)]
pub struct Buffer {
    pub ptr: *mut u8,
    pub len: usize,
    pub owner: *mut core::ffi::c_void,
    pub release:
        Option<unsafe extern "C" fn(owner: *mut core::ffi::c_void, ptr: *mut u8, len: usize)>,
}

/// Pull source; header section 5. Streams may be larger than memory, so a
/// stream never crosses as a buffer. `read` returns bytes written, 0 at end
/// of stream, or a negative status — and a short read is not end of stream.
#[repr(C)]
#[derive(Debug)]
pub struct Reader {
    pub ctx: *mut core::ffi::c_void,
    pub read:
        Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, buf: *mut u8, len: usize) -> i64>,
}

/// Push sink; header section 5. A partial write is legal and the caller
/// re-offers the remainder. `finish` is called exactly once, including on the
/// failure path, with the outcome so far — so a sink can tell a completed
/// stream from an abandoned one.
#[repr(C)]
#[derive(Debug)]
pub struct Writer {
    pub ctx: *mut core::ffi::c_void,
    pub write: Option<
        unsafe extern "C" fn(ctx: *mut core::ffi::c_void, buf: *const u8, len: usize) -> i64,
    >,
    pub finish: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, outcome: i32) -> i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_numbers_are_the_headers_numbers() {
        // Spot-checked against the #defines rather than restated wholesale;
        // the grouping is what matters and the endpoints prove the groups.
        assert_eq!(status::OK, 0);
        assert_eq!(status::UNSUPPORTED, -2);
        assert_eq!(status::MALFORMED, -10);
        assert_eq!(status::CAPACITY, -24);
        assert_eq!(status::PANIC, -41);
    }

    #[test]
    fn retryable_matches_the_header_macro() {
        assert!(status::is_retryable(status::TIMEOUT));
        assert!(status::is_retryable(status::AGAIN));
        assert!(
            !status::is_retryable(status::IO),
            "IO faults repeat; the header says so"
        );
        assert!(!status::is_retryable(status::PANIC));
    }

    #[test]
    fn a_static_str_borrows_correctly() {
        let s = Str::new("core");

        assert_eq!(s.len, 4);
        assert!(!s.ptr.is_null());
        assert!(Str::empty().ptr.is_null());
    }
}
