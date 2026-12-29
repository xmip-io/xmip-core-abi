//! Header section 31: a Work Process design viewed, edited, checked and
//! compiled, through the design format it names. The format is a module's,
//! found among those the program carried and those of the path the caller
//! names (section 26), never one the runtime knows. Each export has section
//! 10's shape, [`DesignFn`](super::design::DesignFn). Declarations only.

/// `xmip_process_design_view_v1`: the design as a designer draws it.
pub const PROCESS_DESIGN_VIEW_ENTRYPOINT: &str = "xmip_process_design_view_v1";

/// `xmip_process_design_edit_v1`: the design's text with one edit made.
pub const PROCESS_DESIGN_EDIT_ENTRYPOINT: &str = "xmip_process_design_edit_v1";

/// `xmip_process_design_check_v1`: what keeps the design from compiling,
/// each by the element it names.
pub const PROCESS_DESIGN_CHECK_ENTRYPOINT: &str = "xmip_process_design_check_v1";

/// `xmip_process_design_compile_v1`: the unit the design compiles to, its
/// folder and each file in it.
pub const PROCESS_DESIGN_COMPILE_ENTRYPOINT: &str = "xmip_process_design_compile_v1";
