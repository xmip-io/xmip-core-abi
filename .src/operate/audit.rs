//! Header section 9: a program's audit record, crossed once.
//!
//! Every Xmip program audits through `xmip-core-audit` (ADR-0062); a .NET
//! program and PowerShell reach it through the runtime's library, whose
//! `xmip_audit_v1` forwards to the capability and writes no record of its
//! own; `xmip_audit_read_v1` reads the records back through the capability's
//! one reader and query (ADR-0062, amendment 2026-09-29). Declarations only;
//! the runtime's tests fail to compile if an export drifts from [`AuditFn`]
//! or [`AuditReadFn`].

use crate::ffi::Str;

/// `xmip_audit_v1`.
pub const AUDIT_ENTRYPOINT: &str = "xmip_audit_v1";

/// `xmip_audit_read_v1`.
pub const AUDIT_READ_ENTRYPOINT: &str = "xmip_audit_read_v1";

/// `XMIP_EVENT_SOURCE`: the Windows Event Log source every Xmip entry is
/// written under when audit cannot persist a record (ADR-0062 clause 3).
pub const EVENT_SOURCE: &str = "Xmip";

/// `XMIP_EVENT_SOURCE_UNREGISTERED`: the sentence an entry opens with when
/// [`EVENT_SOURCE`] is not registered and the entry goes under `.NET Runtime`.
pub const EVENT_SOURCE_UNREGISTERED: &str = "The Xmip event source is not registered and \
     registering it needs elevation once (Install-XmipPrerequisite does it), so this is \
     written under the .NET Runtime source.";

/// Header section 9, `XmipPhase`, as it crosses: the lifecycle phase.
pub mod phase {
    /// `XMIP_PHASE_BEGIN`: the act is beginning.
    pub const BEGIN: i32 = 0;
    /// `XMIP_PHASE_EXECUTE`: the act is under way.
    pub const EXECUTE: i32 = 1;
    /// `XMIP_PHASE_FINISHED`: the act finished.
    pub const FINISHED: i32 = 2;
    /// `XMIP_PHASE_FAILURE`: the act failed; always recorded, whatever the policy.
    pub const FAILURE: i32 = 3;
}

/// Header section 9, `XmipSeverity`, as it crosses.
pub mod severity {
    /// `XMIP_SEVERITY_INFORMATION`: information, the least severe.
    pub const INFORMATION: i32 = 0;
    /// `XMIP_SEVERITY_WARNING`: a warning.
    pub const WARNING: i32 = 1;
    /// `XMIP_SEVERITY_ERROR`: an error; always recorded, at any phase.
    pub const ERROR: i32 = 2;
}

/// Header section 9, `XmipKept`: what became of the record.
pub mod kept {
    /// `XMIP_KEPT_SUPPRESSED`: not kept, as the audit policy has it; never a failure.
    pub const SUPPRESSED: i32 = 0;
    /// `XMIP_KEPT_PERSISTED`: the sink kept it.
    pub const PERSISTED: i32 = 1;
    /// `XMIP_KEPT_OPERATING_SYSTEM`: the sink could not keep it and the operating system's
    /// log does; `said` holds where and why.
    pub const OPERATING_SYSTEM: i32 = 2;
}

/// `xmip_audit_v1`: one record of what `program` did. `properties` holds
/// `properties_len` strings, key then value. What became of it is written to
/// `out_kept`; where it went and why, when it did not go to the sink, into
/// `said` as UTF-8, its true length in `said_len`.
pub type AuditFn = unsafe extern "C" fn(
    program: Str<'_>,
    directory: Str<'_>,
    action: Str<'_>,
    phase: i32,
    severity: i32,
    message: Str<'_>,
    properties: *const Str<'_>,
    properties_len: usize,
    out_kept: *mut i32,
    said: *mut u8,
    said_cap: usize,
    said_len: *mut usize,
) -> i32;

/// `xmip_audit_read_v1`: the records in `directory` a query asks for.
/// `query` holds `query_len` strings, key then value; the answer is the
/// header's JSON, written into `out` as UTF-8, its true length in `out_len`.
pub type AuditReadFn = unsafe extern "C" fn(
    directory: Str<'_>,
    query: *const Str<'_>,
    query_len: usize,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;
