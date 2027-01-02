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
    /// The trait's major version, the descriptor's repeated.
    pub trait_major: u32,
    /// The trait's minor version, the descriptor's repeated.
    pub trait_minor: u32,
    /// Called by the host once, before `start`, with the artifact's TOML fragment.
    pub configure:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, toml: Str<'_>) -> i32>,
    /// Called by the host to start the module; it may be called again after `stop`.
    pub start: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
    /// Called by the host to stop the module, before `destroy`, even where `start` failed.
    pub stop: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
}

/// `XMIP_DIR_RECEIVE`: the transport receives; header section 9. One module
/// may declare both directions — ADR-0010's direction neutrality, which
/// retired a split that once said everything twice across 44 repositories.
pub const DIR_RECEIVE: u32 = 1;
/// `XMIP_DIR_SEND`: the transport sends.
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
    /// The host's own context, handed back to `deliver`.
    pub ctx: *mut core::ffi::c_void,
    /// Called by the module, on a thread of its choosing, with a stream that arrived, its
    /// peer, and the reply channel or null.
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
    /// Configuration and lifecycle, which every trait table begins with.
    pub header: VtableHeader,
    /// The directions declared: `DIR_RECEIVE`, `DIR_SEND`, or both or-ed together.
    pub directions: u32,
    /// Called by the host after `configure` and before `start` with the sink, which
    /// outlives the module; `UNSUPPORTED` where receiving is not declared.
    pub set_sink: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, sink: *const DeliverySink) -> i32,
    >,
    /// Called by the host to send `body`, `reply` null when the artifact is one-way;
    /// `UNSUPPORTED` where sending is not declared.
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
    /// The status it reports.
    pub code: i32,
    /// How severe it is, a `severity` number; any other is read as an error.
    pub severity: i32,
    /// What a person reads: one line, no trailing newline.
    pub message: Str<'a>,
    /// A path expression to where in the stream, or empty.
    pub location: Str<'a>,
    /// The byte offset in the stream, or `u64::MAX` for none.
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
    /// Configuration and lifecycle, which every trait table begins with.
    pub header: VtableHeader,
    /// Called by the host with what identifies a contract in the standard's own terms;
    /// answers the loaded contract, opaque, in `out_contract`.
    pub load: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            descriptor: Str<'_>,
            out_contract: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    /// Called by the host to let a loaded contract go.
    pub release: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, contract: *mut core::ffi::c_void),
    >,
    /// Called by the host to judge `input` against a contract; the diagnostics are
    /// borrowed until the next call, and a stream that holds answers `OK` with `out_len` 0.
    pub validate: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            contract: *mut core::ffi::c_void,
            input: *const Reader,
            out: *mut *const Diagnostic<'_>,
            out_len: *mut usize,
        ) -> i32,
    >,
    /// Called by the host for what the contract already determines about `key`, so an
    /// artifact need not restate it; `NOT_FOUND` where it determines nothing.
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
    /// Configuration and lifecycle, which every trait table begins with.
    pub header: VtableHeader,
    /// Called by the host for what the unit declares — its name, its Correlation Rule and
    /// the names it reads of a Message — in `xmip-core-process`'s declared form.
    pub declared:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, out: *mut Slice<'_>) -> i32>,
    /// Called by the host, from any thread, to take one turn: the Instance, the event and
    /// the time in, the Instance as the turn left it and the acts to carry out, or why
    /// it refused, out.
    pub advance: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            turn: Slice<'_>,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
    /// Trait 1.1: read-only completion model over an Instance and current UTC time.
    /// `NOT_FOUND` means no supported estimate; OK writes nanoseconds since the epoch.
    pub expected_completion: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            instance: Slice<'_>,
            now_unix_nanos: i64,
            out_unix_nanos: *mut i64,
        ) -> i32,
    >,
}

/// `XmipValueKind`; header section 10. A C enum, so an `i32` on the wire.
pub mod value_kind {
    /// `XMIP_VALUE_NULL`: no value.
    pub const NULL: i32 = 0;
    /// `XMIP_VALUE_BOOL`: `true` or `false`, written as the word.
    pub const BOOL: i32 = 1;
    /// `XMIP_VALUE_NUMBER`: a number, written in decimal.
    pub const NUMBER: i32 = 2;
    /// `XMIP_VALUE_STRING`: UTF-8 text.
    pub const STRING: i32 = 3;
    /// `XMIP_VALUE_BINARY`: bytes, as they are.
    pub const BINARY: i32 = 4;
    /// `XMIP_VALUE_SEQUENCE`: an ordered list of values.
    pub const SEQUENCE: i32 = 5;
    /// `XMIP_VALUE_MAP`: values by their keys.
    pub const MAP: i32 = 6;
}

/// Where a Promote unit hands each value it promotes; header section 14.
/// What `promoted` is handed is borrowed for that call.
#[repr(C)]
#[derive(Debug)]
pub struct PromotionSink {
    /// The host's own context, handed back to `promoted`.
    pub ctx: *mut core::ffi::c_void,
    /// Called by the unit with each value it promotes: the context property it goes into,
    /// its leaf kind (a [`value_kind`]), and its bytes.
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
    /// Configuration and lifecycle, which every trait table begins with.
    pub header: VtableHeader,
    /// Called by the host once for each step entry that calls the unit, never per Message;
    /// answers the step opened, or `CONTRACT` refusing the settings, why in `last_error`.
    pub open: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            stage: Str<'_>,
            settings: Str<'_>,
            out_step: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    /// Called by the host to let a step go.
    pub release:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, step: *mut core::ffi::c_void)>,
    /// Called by the host, from any thread and many at once on one step, to read a
    /// Message's content and hand each value found to `sink`.
    pub promote: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            step: *mut core::ffi::c_void,
            content: *const Reader,
            sink: *const PromotionSink,
        ) -> i32,
    >,
}

/// Header section 16: a Work Process design format. Each call takes the design's text and
/// writes its answer, or on `CONTRACT` why it refused, into the host's buffer, or answers
/// `CAPACITY` with the bytes it needs in `out_len`. The module keeps nothing between calls.
#[repr(C)]
#[derive(Debug)]
pub struct DesignFormatVtable {
    /// Configuration and lifecycle, which every trait table begins with.
    pub header: VtableHeader,
    /// Called by the host for the design as a designer draws it, as JSON.
    pub view: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            design: Str<'_>,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
    /// Called by the host for the design's text with one edit, JSON, made to it.
    pub edit: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            design: Str<'_>,
            edit: Str<'_>,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
    /// Called by the host for the program the design compiles to, or every refusal by the
    /// element it names, in `xmip-core-process`'s compiled form: both are `OK`.
    pub compile: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            design: Str<'_>,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_design_format_table_is_the_headers_shape() {
        let pointer = size_of::<usize>();
        assert_eq!(
            size_of::<DesignFormatVtable>(),
            size_of::<VtableHeader>() + 3 * pointer
        );
    }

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
            size_of::<VtableHeader>() + 3 * pointer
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
