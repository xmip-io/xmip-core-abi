//! Header section 30: actions, what the type of an object does (ADR-0052,
//! amendment 2026-12-09).
//!
//! An action belongs to the type of an object; the type implements the
//! trait that declares its actions (`xmip-core-action`, `Actionable`). Each
//! is declared once, as static data, and crosses as a typed identifier: the
//! type's number in the high sixteen bits, the action's in the low. Its
//! kind is closed. The act itself is asked through a surface
//! (`surface::SURFACE_ACT_ENTRYPOINT`). Declarations only; the runtime's
//! tests fail to compile if an export drifts from them.

use crate::ffi::Str;

/// `xmip_action_types_v1`.
pub const ACTION_TYPES_ENTRYPOINT: &str = "xmip_action_types_v1";
/// `xmip_action_preview_v1`.
pub const ACTION_PREVIEW_ENTRYPOINT: &str = "xmip_action_preview_v1";

/// What an action is, closed: `XMIP_ACTION_KIND_*`, `action::ActionKind`'s
/// numbers.
pub mod kind {
    /// Taken at the node that owns the object, through its door.
    pub const ACT: u8 = 0;
    /// A change to cluster.xmip, signed and rolled out the usual way.
    pub const CONFIGURE: u8 = 1;
    /// What changes what a machine trusts, done by its owner (ADR-0034).
    pub const OUTSIDE: u8 = 2;
    /// Declared, and taken nowhere yet.
    pub const NOT_YET_AVAILABLE: u8 = 3;
}

/// `xmip_action_types_v1`: every type Xmip declares and its actions, as
/// JSON. Pure.
pub type ActionTypesFn = unsafe extern "C" fn(out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

/// `xmip_action_preview_v1`: what an operator sees before confirming an
/// action on objects, as JSON. Pure.
pub type ActionPreviewFn =
    unsafe extern "C" fn(input: Str<'_>, out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = include_str!("../../include/xmip_operate.h");

    fn defined(define: &str) -> &'static str {
        HEADER
            .lines()
            .find(|line| line.starts_with(&format!("#define {define} ")))
            .unwrap_or_else(|| panic!("{define} is not in xmip_operate.h"))
    }

    #[test]
    fn every_entrypoint_and_kind_matches_the_header() {
        for (define, name) in [
            ("XMIP_ACTION_TYPES_ENTRYPOINT", ACTION_TYPES_ENTRYPOINT),
            ("XMIP_ACTION_PREVIEW_ENTRYPOINT", ACTION_PREVIEW_ENTRYPOINT),
        ] {
            let line = defined(define);
            assert!(line.ends_with(&format!("\"{name}\"")), "{line}");
        }
        for (define, number) in [
            ("XMIP_ACTION_KIND_ACT", kind::ACT),
            ("XMIP_ACTION_KIND_CONFIGURE", kind::CONFIGURE),
            ("XMIP_ACTION_KIND_OUTSIDE", kind::OUTSIDE),
            (
                "XMIP_ACTION_KIND_NOT_YET_AVAILABLE",
                kind::NOT_YET_AVAILABLE,
            ),
        ] {
            let line = defined(define);
            assert!(line.ends_with(&format!(" {number}")), "{line}");
        }
    }
}
