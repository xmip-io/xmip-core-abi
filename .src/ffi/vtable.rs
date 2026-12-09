//! The trait tables of the wire form: header sections 8 to 14. Every table
//! begins with the [`VtableHeader`]; the transport's, the contract's, the
//! Work Process unit's and the Promote unit's follow it, with what each hands
//! the host back.

use super::{Reader, Slice, Str, Writer};

/// Every trait table begins with this; header section 8. `trait_major` and
/// `trait_minor` repeat the descriptor's, and a table that states another
/// version is refused before anything on it is called. `configure` runs
/// once before `start`; `start` and `stop` may repeat in that order; calls on
/// the trait itself are legal only between them, for every trait, a unit's
/// included. Conformance rule 7: a module tolerates `stop` without `start`
/// and unknown keys in the TOML fragment, because a host crashing during
/// recovery calls these in orders no happy path produces.
#[repr(C)]
#[derive(Debug)]
pub struct VtableHeader {
    pub trait_major: u32,
    pub trait_minor: u32,
    pub configure: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, toml: Str<'_>) -> i32>,
    pub start: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
    pub stop: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
}

/// `XMIP_DIR_RECEIVE` / `XMIP_DIR_SEND`; header section 9. One module may
/// declare both — ADR-0010's direction neutrality, which retired a split that
/// once said everything twice across 44 repositories.
pub const DIR_RECEIVE: u32 = 1;
pub const DIR_SEND: u32 = 2;

/// Where a receiving transport hands a stream to the host; header section 9.
/// The one place the boundary is concurrent in the module-to-host direction:
/// the module calls `deliver` on threads of its own choosing, and the host's
/// sink is thread-safe (specification section 5). `reply` is null when the
/// transport has no reply channel — a fact about the protocol, never about
/// the artifact.
#[repr(C)]
#[derive(Debug)]
pub struct DeliverySink {
    pub ctx: *mut core::ffi::c_void,
    pub deliver: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            body: *const Reader,
            peer: Str<'_>,
            reply: *const Writer,
        ) -> i32,
    >,
}

/// The transport trait table; header section 9. Receiving is push — the host
/// installs the sink after `configure` and before `start`, and the module
/// delivers when a stream arrives. Sending is pull. A module that declares
/// one direction answers `UNSUPPORTED` from the other.
#[repr(C)]
#[derive(Debug)]
pub struct TransportVtable {
    pub header: VtableHeader,
    pub directions: u32,
    pub set_sink: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, sink: *const DeliverySink) -> i32,
    >,
    pub send: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            body: *const Reader,
            reply: *const Writer,
        ) -> i32,
    >,
}

/// One thing the module has to say about a stream; header section 3. Borrowed
/// from the module and valid until the next call on the same instance, which
/// `'a` is. `offset` is `u64::MAX` when the diagnostic has no byte position.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Diagnostic<'a> {
    pub code: i32,
    pub message: Str<'a>,
    pub location: Str<'a>,
    pub offset: u64,
}

/// The contract trait table; header section 12. `load` interprets the
/// descriptor in the standard's own terms — a schema document, a pattern, a
/// message type — and hands back an opaque contract; `validate` judges a
/// stream against it, `OK` with `out_len` 0 when the stream holds; `implies`
/// answers what the contract already determines about a key, or `NOT_FOUND`.
/// The Rust technologies under `xmip-core-contract` implement the same shape
/// through the `Contract` trait; this is the form a module in any other
/// language presents (ADR-0042 decision 3).
#[repr(C)]
#[derive(Debug)]
pub struct ContractVtable {
    pub header: VtableHeader,
    pub load: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            descriptor: Str<'_>,
            out_contract: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    pub release: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, contract: *mut core::ffi::c_void),
    >,
    pub validate: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            contract: *mut core::ffi::c_void,
            input: *const Reader,
            out: *mut *const Diagnostic<'_>,
            out_len: *mut usize,
        ) -> i32,
    >,
    pub implies: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            contract: *mut core::ffi::c_void,
            key: Str<'_>,
            out: *mut Str<'_>,
        ) -> i32,
    >,
}

/// Header section 13: a Work Process unit, advanced one turn at a time.
/// `declared` borrows what the unit declares until `destroy`; `advance`
/// writes a turn's answer into the host's buffer, or answers `CAPACITY`
/// with the bytes it needs in `out_len`. The module keeps nothing between
/// turns, so between `start` and `stop` `advance` is called from any thread,
/// many at once.
#[repr(C)]
#[derive(Debug)]
pub struct WorkProcessVtable {
    pub header: VtableHeader,
    pub declared:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, out: *mut Slice<'_>) -> i32>,
    pub advance: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            turn: Slice<'_>,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
}

/// `XmipValueKind`; header section 10. A C enum, so an `i32` on the wire.
pub mod value_kind {
    pub const NULL: i32 = 0;
    pub const BOOL: i32 = 1;
    pub const NUMBER: i32 = 2;
    pub const STRING: i32 = 3;
    pub const BINARY: i32 = 4;
    pub const SEQUENCE: i32 = 5;
    pub const MAP: i32 = 6;
}

/// Where a Promote unit hands each value it promotes; header section 14.
/// What `promoted` is handed is borrowed for that call.
#[repr(C)]
#[derive(Debug)]
pub struct PromotionSink {
    pub ctx: *mut core::ffi::c_void,
    pub promoted: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            property: Str<'_>,
            kind: i32,
            value: Slice<'_>,
        ) -> i32,
    >,
}

/// Header section 14: a Promote unit. `open` takes a step entry's stage word
/// and its settings as one JSON object and gives back the step, once per
/// entry; `promote` reads a Message's content and hands each value found to
/// the sink, from any thread, many at once; `release` lets a step go.
#[repr(C)]
#[derive(Debug)]
pub struct PromoteVtable {
    pub header: VtableHeader,
    pub open: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            stage: Str<'_>,
            settings: Str<'_>,
            out_step: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    pub release:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, step: *mut core::ffi::c_void)>,
    pub promote: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            step: *mut core::ffi::c_void,
            content: *const Reader,
            sink: *const PromotionSink,
        ) -> i32,
    >,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_promote_table_is_the_headers_shape() {
        let pointer = size_of::<usize>();
        assert_eq!(
            size_of::<PromoteVtable>(),
            size_of::<VtableHeader>() + 3 * pointer
        );
        assert_eq!(size_of::<PromotionSink>(), 2 * pointer);
        assert_eq!(value_kind::BINARY, 4);
    }

    #[test]
    fn the_work_process_table_is_the_headers_shape() {
        let pointer = size_of::<usize>();
        assert_eq!(
            size_of::<WorkProcessVtable>(),
            size_of::<VtableHeader>() + 2 * pointer
        );
    }

    #[test]
    fn the_contract_table_is_the_headers_shape() {
        // Five words of header, then four function pointers, on the wire.
        let pointer = size_of::<usize>();
        assert_eq!(
            size_of::<ContractVtable>(),
            size_of::<VtableHeader>() + 4 * pointer
        );
        assert_eq!(size_of::<Diagnostic<'_>>(), 8 + 2 * 2 * pointer + 8);
    }
}
