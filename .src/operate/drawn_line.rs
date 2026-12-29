//! Header section 32: the lines of a map, drawn by the one rule every
//! surface draws by. The export has section 10's shape,
//! [`DesignFn`](super::design::DesignFn). Declarations only.

/// `xmip_drawn_lines_v1`: a drawing's boxes and lines in; each line's path,
/// the points asked for on it and how far it reaches out.
pub const DRAWN_LINES_ENTRYPOINT: &str = "xmip_drawn_lines_v1";
