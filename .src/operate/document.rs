//! Header section 27: a configuration document read, written, one key of it
//! set, and kept whole on storage (ADR-0031, amendment 2026-11-17). Every document a surface
//! reads or writes is read by `xmip-core-configure`, the runtime's one
//! reader, and crosses as JSON, in memory only. Declarations only; the
//! runtime's tests fail to compile if an export drifts from [`DocumentFn`]
//! or [`DocumentKeepFn`].

use core::ffi::c_void;

use crate::ffi::{Slice, Str};

/// `xmip_document_read_v1`: TOML text in, the document as JSON out.
pub const DOCUMENT_READ_ENTRYPOINT: &str = "xmip_document_read_v1";

/// `xmip_document_write_v1`: a JSON object in, the TOML text it writes out.
pub const DOCUMENT_WRITE_ENTRYPOINT: &str = "xmip_document_write_v1";

/// `xmip_document_set_v1`: TOML text and an edit in, the text with that
/// one key set or removed out, everything else as written.
pub const DOCUMENT_SET_ENTRYPOINT: &str = "xmip_document_set_v1";

/// `xmip_document_keep_v1`: a file's bytes in, kept whole in place of what
/// was there.
pub const DOCUMENT_KEEP_ENTRYPOINT: &str = "xmip_document_keep_v1";

/// Asked with its context once the bytes are on storage, just before they
/// take the file's place: zero refuses them.
pub type KeepAllowedFn = unsafe extern "C" fn(context: *mut c_void) -> i32;

/// The shape of [`DOCUMENT_KEEP_ENTRYPOINT`].
pub type DocumentKeepFn = unsafe extern "C" fn(
    path: Str<'_>,
    bytes: Slice<'_>,
    allowed: Option<KeepAllowedFn>,
    context: *mut c_void,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// The shape of section 10's exports, which these take too.
pub type DocumentFn = super::design::DesignFn;
