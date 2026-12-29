//! Header section 26: a module library, probed (ADR-0012, amendment
//! 2026-11-17), and every module a path provides, those the program carried
//! among them. The opening and the judgment are the runtime loader's, the
//! one a node opens its modules with; every surface shows what it answers.
//! Declarations only; the runtime's tests fail to compile if an export
//! drifts from its type here.

use crate::ffi::{CreateModuleFn, Str};

/// `xmip_module_probe_v1`.
pub const MODULE_PROBE_ENTRYPOINT: &str = "xmip_module_probe_v1";

/// `xmip_modules_v1`: a folder's path in, or empty for what the program
/// carried alone; every module out, in [`ModuleProbeFn`]'s shape.
pub const MODULES_ENTRYPOINT: &str = "xmip_modules_v1";

/// `xmip_module_carry_v1`.
pub const MODULE_CARRY_ENTRYPOINT: &str = "xmip_module_carry_v1";

/// `xmip_module_probe_v1`: the library's path in, what it declares, why it
/// could not be asked or why the host refuses it, and the lines it logged
/// out, as JSON in `out` as UTF-8, its true length in `out_len` whether or
/// not it fit.
pub type ModuleProbeFn =
    unsafe extern "C" fn(library: Str<'_>, out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

/// `xmip_module_carry_v1`: the entrypoint of a module the calling program
/// links, `None` for null, answered from then on as a library's on a path
/// is; the refusal in `out` where the host refuses it.
pub type ModuleCarryFn = unsafe extern "C" fn(
    create: Option<CreateModuleFn>,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;
