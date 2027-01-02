//! The operator boundary: `#[repr(C)]` mirrors of `include/xmip_operate.h`.
//!
//! ADR-0027. The module header is the boundary things plug *into*; this is the
//! one that drives Xmip *from outside*, and its shape is opposite: a surface
//! calls functions the runtime implements. It shares [`ffi::Str`](crate::ffi::Str) and the
//! status codes with the module boundary and nothing above them, and it
//! versions apart — [`XMIP_OPERATE_VERSION`] is not [`crate::XMIP_ABI_VERSION`].
//!
//! Same rules as `ffi.rs`: the header is normative, the names follow it less
//! the `Xmip` prefix, and where the two disagree the header is right. The
//! tests at the foot read the header itself and check every constant, so that
//! disagreement fails a build rather than surfacing in a surface.
//!
//! Declarations only, no dereferencing, no `unsafe` — the workspace's
//! `deny(unsafe_code)` stands. What a [`Str`] here borrows carries its
//! lifetime, as `ffi.rs` says.

use core::ffi::c_void;

use crate::ffi::Str;

/// Header section 1. Versioned apart from the module boundary on purpose; 2
/// since section 8's bands and columns were renumbered in place, 3 since an
/// act's outcome may be uncertain, so a surface and a library a version
/// apart refuse each other.
pub const XMIP_OPERATE_VERSION: u32 = 3;

/// Header section 1. The one symbol a runtime exports for surfaces.
pub const XMIP_OPERATE_ENTRYPOINT: &str = "xmip_operate_v1";

/// Header section 1. Optional wake-up signal for observer surfaces.
pub const XMIP_WAIT_CHANGE_ENTRYPOINT: &str = "xmip_wait_change_v1";

/// Header section 2. A Xmip URI, borrowed. The one scope tree, ADR-0027
/// clause 4, with a Party as a query filter and never a level.
pub type Scope<'a> = Str<'a>;

/// Header section 3, as it crosses: an `int`. Health is a mood, not a color
/// (observability-model §6). The leaf moods in worsening order, then `HOLDING`,
/// the rollup mood a parent shows when anything below it is not `FINE` (ADR-0041).
pub mod health {
    /// `XMIP_HEALTH_FINE`: results flowing.
    pub const FINE: i32 = 0;
    /// `XMIP_HEALTH_PAUSED`: a deliberate hold; an operator is working on it.
    pub const PAUSED: i32 = 1;
    /// `XMIP_HEALTH_WORKING`: handling the load.
    pub const WORKING: i32 = 2;
    /// `XMIP_HEALTH_STRESSED`: strained; change the load.
    pub const STRESSED: i32 = 3;
    /// `XMIP_HEALTH_EXHAUSTED`: spent; replace hardware.
    pub const EXHAUSTED: i32 = 4;
    /// `XMIP_HEALTH_DONE`: blocked or failed, as by a certificate, a password or a missing
    /// folder; a node that does not answer is `DONE` there.
    pub const DONE: i32 = 5;
    /// `XMIP_HEALTH_HOLDING`: the rollup mood; something beneath is not `FINE`, so drill in.
    pub const HOLDING: i32 = 6;
}

/// Header section 4, as it crosses: the six counts, then the pressure on
/// what a node bounds, each a level (ADR-0076 clause 1), then the time
/// from a document's drop to its arrival and what Xmip Storage keeps and
/// how fast it grows (ADR-0072, amendment 2026-12-09).
pub mod counted {
    /// `XMIP_COUNTED_STREAMS`: Streams, as a Receive Location takes them.
    pub const STREAMS: i32 = 1;
    /// `XMIP_COUNTED_MESSAGES`: Messages, as a Send Location sends them.
    pub const MESSAGES: i32 = 2;
    /// `XMIP_COUNTED_JOURNEYS`: Journeys, as a Work Process runs them.
    pub const JOURNEYS: i32 = 3;
    /// `XMIP_COUNTED_BYTES`: bytes, its own unit where the others are counts.
    pub const BYTES: i32 = 4;
    /// `XMIP_COUNTED_RETRYING`: the work items now awaiting another attempt.
    pub const RETRYING: i32 = 5;
    /// `XMIP_COUNTED_FAILED`: the unsuccessful outcomes over the window.
    pub const FAILED: i32 = 6;
    /// `XMIP_COUNTED_THREADS`: a pool's threads, a level.
    pub const THREADS: i32 = 7;
    /// `XMIP_COUNTED_THREADS_MOST`: the most threads that pool may run.
    pub const THREADS_MOST: i32 = 8;
    /// `XMIP_COUNTED_PLACES`: the places held, a level.
    pub const PLACES: i32 = 9;
    /// `XMIP_COUNTED_PLACES_MOST`: the most places that may be held.
    pub const PLACES_MOST: i32 = 10;
    /// `XMIP_COUNTED_HELD_BYTES`: the bytes a byte budget holds, a level.
    pub const HELD_BYTES: i32 = 11;
    /// `XMIP_COUNTED_HELD_BYTES_MOST`: the most bytes that budget may hold.
    pub const HELD_BYTES_MOST: i32 = 12;
    /// `XMIP_COUNTED_WAITING`: the work waiting for room, a level.
    pub const WAITING: i32 = 13;
    /// `XMIP_COUNTED_WAITED_MS`: how long the longest waiting has waited, in milliseconds.
    pub const WAITED_MS: i32 = 14;
    /// `XMIP_COUNTED_SYNC_US`: the Ledger's last sync, in microseconds.
    pub const SYNC_US: i32 = 15;
    /// `XMIP_COUNTED_ROOM_BYTES`: the room left where Xmip Storage keeps its files, in bytes.
    pub const ROOM_BYTES: i32 = 16;
    /// `XMIP_COUNTED_LATENCY_US`: the median time from a document's drop to its arrival
    /// where a Send Port sent it, in microseconds, published at the Port.
    pub const LATENCY_US: i32 = 17;
    /// `XMIP_COUNTED_STORED_BYTES`: the bytes the node's own Xmip Storage keeps in its files.
    pub const STORED_BYTES: i32 = 18;
    /// `XMIP_COUNTED_GROWTH_BYTES_PER_HOUR`: how fast those bytes grew since the node started.
    pub const GROWTH_BYTES_PER_HOUR: i32 = 19;
    /// Send passes actually retried after a previous attempt.
    pub const RETRY_ATTEMPTS: i32 = 20;
    /// Retried send passes that delivered the Message.
    pub const RETRY_SUCCESSES: i32 = 21;
    /// Age in milliseconds of the oldest known pending retry.
    pub const RETRY_OLDEST_MS: i32 = 22;
    /// Unix time in nanoseconds when the node started its counters.
    pub const PUBLISHER_STARTED_NS: i32 = 23;
}

// The typed `Health` and `Counted` enums live in `xmip-core-observe`, which owns
// the domain model (observability-model.md section 6, ADR-0027 clause 5). This
// crate keeps only the wire vocabulary — the `health::` and `counted::` int
// constants and the `#[repr(C)]` structs below — and the one conversion between
// the enum and the wire int lives where the exports are, xmip-core-operate's
// `src/wire.rs` (ADR-0058, amendment 2026-11-16), the single place that has both.
// ADR-0009-era duplication removed 2026-09-06.
//
// That placement was re-examined on 2026-09-19 and kept (ADR-0058). Bringing
// the table here would make a Foundation crate depend on `xmip-core-observe`,
// which is Operation; taking the constants to `observe` would put the wire
// vocabulary somewhere the header cannot be checked against it. The bridge is
// the only crate that legitimately has both.

/// Header section 3. One scope's health and the evidence behind it, each
/// borrowed for `'a`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HealthEntry<'a> {
    /// The scope whose health this is.
    pub scope: Scope<'a>,
    /// Its mood, a [`health`] value.
    pub health: i32,
    /// How far from healthy, 0 to 100, shading the color. Paused is 30.
    pub severity: u8,
    /// The one line an operator reads first; may be empty only for `FINE`.
    pub evidence: Str<'a>,
    /// When the runtime took the snapshot, not when the surface asked, so staleness shows.
    pub observed_unix_nanos: i64,
}

/// Header section 4. A scope, what was counted, the value, its window, and
/// when it was taken — the last so that staleness is visible. The scope is
/// borrowed for `'a`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Measurement<'a> {
    /// The scope measured; a cluster's or a node's figure is the sum beneath it.
    pub scope: Scope<'a>,
    /// What was counted, a [`counted`] value.
    pub counted: i32,
    /// The count, the bytes or the level.
    pub value: u64,
    /// When the window the value covers began.
    pub window_start_unix_nanos: i64,
    /// When that window ended.
    pub window_end_unix_nanos: i64,
    /// When the runtime took it, so staleness shows.
    pub observed_unix_nanos: i64,
}

/// `health` in the table. Fill up to `cap`, report the true count in
/// `out_len`, return a status.
pub type HealthFn = unsafe extern "C" fn(
    ctx: *mut c_void,
    scope: Scope<'_>,
    out: *mut HealthEntry<'_>,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// `measure` in the table. Same shape.
pub type MeasureFn = unsafe extern "C" fn(
    ctx: *mut c_void,
    scope: Scope<'_>,
    counted: i32,
    out: *mut Measurement<'_>,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// `pause` in the table: everything at and beneath the scope, by `who`.
pub type PauseFn = unsafe extern "C" fn(ctx: *mut c_void, scope: Scope<'_>, who: Str<'_>) -> i32;

/// `resume` in the table.
pub type ResumeFn = unsafe extern "C" fn(ctx: *mut c_void, scope: Scope<'_>) -> i32;

/// `destroy` in the table.
pub type DestroyFn = unsafe extern "C" fn(ctx: *mut c_void);

/// Header section 5. What a surface calls. Filled by the runtime, held by the
/// surface. No "count now", no "refresh": a surface reads what was published.
#[repr(C)]
#[derive(Debug)]
pub struct Operate {
    /// The operator boundary's version the runtime filled the table for.
    pub abi_version: u32,
    /// The runtime's own context, handed back to every function in the table.
    pub ctx: *mut c_void,
    /// Health for a scope and everything beneath it, worst first.
    pub health: Option<HealthFn>,
    /// Measurements for a scope, one per counted kind that has a value.
    pub measure: Option<MeasureFn>,
    /// Pauses everything at and beneath a scope; `NOT_FOUND` when it names nothing.
    pub pause: Option<PauseFn>,
    /// Puts back what a pause held.
    pub resume: Option<ResumeFn>,
    /// Releases the table; nothing borrowed from it is valid after.
    pub destroy: Option<DestroyFn>,
}

/// Header section 5. Wait for the immutable published snapshot to advance.
pub type WaitChangeFn =
    unsafe extern "C" fn(after_revision: u64, timeout_ms: u32, out_revision: *mut u64) -> i32;

/// Header section 5. The exported entrypoint's shape.
pub type OperateFn = unsafe extern "C" fn(version: u32, out: *mut Operate) -> i32;

/// Header section 6. Start a node from a saved configuration file.
pub const XMIP_START_ENTRYPOINT: &str = "xmip_start_v1";

/// Header section 6. Validate configuration text without applying it.
pub const XMIP_VALIDATE_ENTRYPOINT: &str = "xmip_validate_v1";

/// Header section 6. `xmip_start_v1`: a path to a saved configuration.
pub type StartFn = unsafe extern "C" fn(path: Str<'_>) -> i32;

/// Header section 6. `xmip_validate_v1`: configuration text in, the report
/// written into `report` as UTF-8, its true length in `out_len`.
pub type ValidateFn = unsafe extern "C" fn(
    configuration: Str<'_>,
    report: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;

pub mod action;
pub mod audit;
pub mod catalogue;
pub mod dead_message;
pub mod design;
pub mod document;
pub mod drawn_line;
pub mod event;
pub mod instance;
pub mod message;
pub mod module_probe;
pub mod process;
pub mod process_design;
pub mod publication;
pub mod remote;
pub mod report;
pub mod rule;
pub mod scope_index;
pub mod secret;
pub mod subscription;
pub mod surface;
pub mod words;

#[cfg(test)]
mod tests {
    use super::*;

    /// The header itself, at compile time. Moving or renaming it fails here.
    const HEADER: &str = include_str!("../include/xmip_operate.h");
    /// The one it includes, whose severities it takes.
    const MODULE_HEADER: &str = include_str!("../include/xmip_module.h");

    /// `NAME = value,` or `#define NAME value` in the header, as an integer.
    fn header_value(name: &str) -> i64 {
        for line in HEADER.lines().chain(MODULE_HEADER.lines()) {
            let line = line.trim();

            if let Some(rest) = line.strip_prefix("#define ") {
                let mut parts = rest.split_whitespace();

                if parts.next() == Some(name) {
                    let raw = parts.next().expect("a value").trim_end_matches('u');

                    return raw.parse().expect("an integer");
                }
            }

            if let Some(rest) = line.strip_prefix(name) {
                let rest = rest.trim_start();

                if let Some(value) = rest.strip_prefix('=') {
                    let raw = value.trim().trim_end_matches(',');

                    return raw.parse().expect("an integer");
                }
            }
        }

        panic!("{name} is in neither header");
    }

    #[test]
    fn the_version_matches_the_header_and_is_not_the_module_version() {
        assert_eq!(
            i64::from(XMIP_OPERATE_VERSION),
            header_value("XMIP_OPERATE_VERSION")
        );
        // Versioned apart is the whole point. If these ever coincide by
        // accident, the next bump to one will look like a bump to both.
        assert!(HEADER.contains("versions apart"));
    }

    #[test]
    fn the_entrypoint_matches_the_header() {
        assert!(HEADER.contains(&format!("\"{XMIP_OPERATE_ENTRYPOINT}\"")));
        assert!(HEADER.contains(&format!("\"{XMIP_WAIT_CHANGE_ENTRYPOINT}\"")));
        assert!(HEADER.contains("XmipWaitChangeFn"));
    }

    #[test]
    fn every_rule_entrypoint_matches_the_header() {
        for (define, name) in [
            (
                "XMIP_SCOPE_CONTAINS_ENTRYPOINT",
                rule::SCOPE_CONTAINS_ENTRYPOINT,
            ),
            (
                "XMIP_SCOPE_MATCHES_ENTRYPOINT",
                rule::SCOPE_MATCHES_ENTRYPOINT,
            ),
            ("XMIP_SCOPE_PARTS_ENTRYPOINT", rule::SCOPE_PARTS_ENTRYPOINT),
            ("XMIP_SCOPE_NODE_ENTRYPOINT", rule::SCOPE_NODE_ENTRYPOINT),
            ("XMIP_STAGE_WORDS_ENTRYPOINT", rule::STAGE_WORDS_ENTRYPOINT),
            ("XMIP_ROLE_WORDS_ENTRYPOINT", rule::ROLE_WORDS_ENTRYPOINT),
            (
                "XMIP_ROLE_DECLARED_ENTRYPOINT",
                rule::ROLE_DECLARED_ENTRYPOINT,
            ),
            ("XMIP_ROLE_STAGES_ENTRYPOINT", rule::ROLE_STAGES_ENTRYPOINT),
            (
                "XMIP_ROLE_PURPOSE_ENTRYPOINT",
                rule::ROLE_PURPOSE_ENTRYPOINT,
            ),
            ("XMIP_HEALTH_WORD_ENTRYPOINT", rule::HEALTH_WORD_ENTRYPOINT),
            (
                "XMIP_HEALTH_COLOR_ENTRYPOINT",
                rule::HEALTH_COLOR_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_MEANING_ENTRYPOINT",
                rule::HEALTH_MEANING_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_NAMED_ENTRYPOINT",
                rule::HEALTH_NAMED_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_ORDER_ENTRYPOINT",
                rule::HEALTH_ORDER_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_ROLLED_ENTRYPOINT",
                rule::HEALTH_ROLLED_ENTRYPOINT,
            ),
            (
                "XMIP_COUNTED_WORD_ENTRYPOINT",
                rule::COUNTED_WORD_ENTRYPOINT,
            ),
            (
                "XMIP_COUNTED_MEANING_ENTRYPOINT",
                rule::COUNTED_MEANING_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_COUNTED_ENTRYPOINT",
                rule::STAGE_COUNTED_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_PAUSABLE_ENTRYPOINT",
                rule::STAGE_PAUSABLE_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_LOCATION_ENTRYPOINT",
                rule::STAGE_LOCATION_ENTRYPOINT,
            ),
            (
                "XMIP_CAPABILITY_PUBLISHED_ENTRYPOINT",
                rule::CAPABILITY_PUBLISHED_ENTRYPOINT,
            ),
            (
                "XMIP_CAPABILITY_ENTRY_ENTRYPOINT",
                rule::CAPABILITY_ENTRY_ENTRYPOINT,
            ),
            ("XMIP_AUDIT_ENTRYPOINT", audit::AUDIT_ENTRYPOINT),
            ("XMIP_AUDIT_READ_ENTRYPOINT", audit::AUDIT_READ_ENTRYPOINT),
            ("XMIP_EVENT_SOURCE", audit::EVENT_SOURCE),
            (
                "XMIP_EVENT_SOURCE_UNREGISTERED",
                audit::EVENT_SOURCE_UNREGISTERED,
            ),
            ("XMIP_START_ENTRYPOINT", XMIP_START_ENTRYPOINT),
            ("XMIP_VALIDATE_ENTRYPOINT", XMIP_VALIDATE_ENTRYPOINT),
            (
                "XMIP_INTEGRATION_ENTRYPOINT",
                design::INTEGRATION_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_VIEWS_ENTRYPOINT",
                design::CLUSTER_VIEWS_ENTRYPOINT,
            ),
            (
                "XMIP_FILTER_STRUCTURE_ENTRYPOINT",
                design::FILTER_STRUCTURE_ENTRYPOINT,
            ),
            (
                "XMIP_FILTER_TEXT_ENTRYPOINT",
                design::FILTER_TEXT_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_EDIT_ENTRYPOINT",
                design::CLUSTER_EDIT_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_SLICES_ENTRYPOINT",
                design::CLUSTER_SLICES_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_CHECK_ENTRYPOINT",
                design::CLUSTER_CHECK_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_RUNS_ENTRYPOINT",
                design::CLUSTER_RUNS_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_PUBLISH_ENTRYPOINT",
                design::CLUSTER_PUBLISH_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DECLARE_ENTRYPOINT",
                process::PROCESS_DECLARE_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DECLARATIONS_ENTRYPOINT",
                process::PROCESS_DECLARATIONS_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_UNDECLARE_ENTRYPOINT",
                process::PROCESS_UNDECLARE_ENTRYPOINT,
            ),
            ("XMIP_REPORT_ENTRYPOINT", report::REPORT_ENTRYPOINT),
            (
                "XMIP_MODULE_PROBE_ENTRYPOINT",
                module_probe::MODULE_PROBE_ENTRYPOINT,
            ),
            ("XMIP_MODULES_ENTRYPOINT", module_probe::MODULES_ENTRYPOINT),
            (
                "XMIP_MODULE_CARRY_ENTRYPOINT",
                module_probe::MODULE_CARRY_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DESIGN_VIEW_ENTRYPOINT",
                process_design::PROCESS_DESIGN_VIEW_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DESIGN_EDIT_ENTRYPOINT",
                process_design::PROCESS_DESIGN_EDIT_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DESIGN_CHECK_ENTRYPOINT",
                process_design::PROCESS_DESIGN_CHECK_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DESIGN_COMPILE_ENTRYPOINT",
                process_design::PROCESS_DESIGN_COMPILE_ENTRYPOINT,
            ),
            (
                "XMIP_DRAWN_LINES_ENTRYPOINT",
                drawn_line::DRAWN_LINES_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_READ_ENTRYPOINT",
                document::DOCUMENT_READ_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_WRITE_ENTRYPOINT",
                document::DOCUMENT_WRITE_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_SET_ENTRYPOINT",
                document::DOCUMENT_SET_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_KEEP_ENTRYPOINT",
                document::DOCUMENT_KEEP_ENTRYPOINT,
            ),
        ] {
            let line = HEADER
                .lines()
                .find(|line| line.starts_with(&format!("#define {define} ")))
                .unwrap_or_else(|| panic!("{define} is not in xmip_operate.h"));

            assert!(line.ends_with(&format!("\"{name}\"")), "{line}");
        }
    }

    #[test]
    fn every_health_value_matches_the_header() {
        assert_eq!(i64::from(health::FINE), header_value("XMIP_HEALTH_FINE"));
        assert_eq!(
            i64::from(health::PAUSED),
            header_value("XMIP_HEALTH_PAUSED")
        );
        assert_eq!(
            i64::from(health::WORKING),
            header_value("XMIP_HEALTH_WORKING")
        );
        assert_eq!(
            i64::from(health::STRESSED),
            header_value("XMIP_HEALTH_STRESSED")
        );
        assert_eq!(
            i64::from(health::EXHAUSTED),
            header_value("XMIP_HEALTH_EXHAUSTED")
        );
        assert_eq!(i64::from(health::DONE), header_value("XMIP_HEALTH_DONE"));
        assert_eq!(
            i64::from(health::HOLDING),
            header_value("XMIP_HEALTH_HOLDING")
        );
        assert!(HEADER.contains("XmipHealthMeaningFn"));
    }

    #[test]
    fn every_counted_value_matches_the_header() {
        for (name, value) in [
            ("XMIP_COUNTED_STREAMS", counted::STREAMS),
            ("XMIP_COUNTED_MESSAGES", counted::MESSAGES),
            ("XMIP_COUNTED_JOURNEYS", counted::JOURNEYS),
            ("XMIP_COUNTED_BYTES", counted::BYTES),
            ("XMIP_COUNTED_RETRYING", counted::RETRYING),
            ("XMIP_COUNTED_FAILED", counted::FAILED),
            ("XMIP_COUNTED_THREADS", counted::THREADS),
            ("XMIP_COUNTED_THREADS_MOST", counted::THREADS_MOST),
            ("XMIP_COUNTED_PLACES", counted::PLACES),
            ("XMIP_COUNTED_PLACES_MOST", counted::PLACES_MOST),
            ("XMIP_COUNTED_HELD_BYTES", counted::HELD_BYTES),
            ("XMIP_COUNTED_HELD_BYTES_MOST", counted::HELD_BYTES_MOST),
            ("XMIP_COUNTED_WAITING", counted::WAITING),
            ("XMIP_COUNTED_WAITED_MS", counted::WAITED_MS),
            ("XMIP_COUNTED_SYNC_US", counted::SYNC_US),
            ("XMIP_COUNTED_ROOM_BYTES", counted::ROOM_BYTES),
            ("XMIP_COUNTED_LATENCY_US", counted::LATENCY_US),
            ("XMIP_COUNTED_STORED_BYTES", counted::STORED_BYTES),
            (
                "XMIP_COUNTED_GROWTH_BYTES_PER_HOUR",
                counted::GROWTH_BYTES_PER_HOUR,
            ),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
        assert!(HEADER.contains("XmipCountedMeaningFn"));
    }

    #[test]
    fn every_audit_value_matches_the_header() {
        for (name, value) in [
            ("XMIP_PHASE_BEGIN", audit::phase::BEGIN),
            ("XMIP_PHASE_EXECUTE", audit::phase::EXECUTE),
            ("XMIP_PHASE_FINISHED", audit::phase::FINISHED),
            ("XMIP_PHASE_FAILURE", audit::phase::FAILURE),
            ("XMIP_SEVERITY_INFORMATION", audit::severity::INFORMATION),
            ("XMIP_SEVERITY_WARNING", audit::severity::WARNING),
            ("XMIP_SEVERITY_ERROR", audit::severity::ERROR),
            ("XMIP_KEPT_SUPPRESSED", audit::kept::SUPPRESSED),
            ("XMIP_KEPT_PERSISTED", audit::kept::PERSISTED),
            ("XMIP_KEPT_OPERATING_SYSTEM", audit::kept::OPERATING_SYSTEM),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
    }

    #[test]
    fn every_report_kind_matches_the_header() {
        for (name, value) in [
            ("XMIP_REPORT_EXISTING_DATA", report::kind::EXISTING_DATA),
            ("XMIP_REPORT_QUEST", report::kind::QUEST),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
        assert!(HEADER.contains("XmipReportFn"));
    }

    #[test]
    fn the_wire_structs_are_plain_c_layouts() {
        // repr(C) with only scalars and Str inside, so a surface in any
        // language reads them by offset. Sizes are what C would compute.
        // i32 health + u8 severity + 3 bytes of padding is the second 8.
        assert_eq!(
            size_of::<HealthEntry<'_>>(),
            2 * size_of::<Str<'_>>() + 8 + 8
        );
        assert_eq!(
            size_of::<Measurement<'_>>(),
            size_of::<Str<'_>>() + 8 + 8 + 3 * 8
        );
    }

    #[test]
    fn the_header_includes_the_module_header_and_defines_no_primitive_twice() {
        // Sections 2, 3 and 5 are shared and nothing above them is. A second
        // XmipStr would be two definitions of one thing across two audiences.
        assert!(HEADER.contains("#include \"xmip_module.h\""));
        assert!(!HEADER.contains("} XmipStr;"));
        assert!(!HEADER.contains("} XmipSlice;"));
        // The definition, not a mention: the operator header may name a status
        // in prose (it does, describing what validate returns) but must not
        // #define one — those belong to xmip_module.h it includes.
        assert!(!HEADER.contains("#define XMIP_OK"));
    }
}
