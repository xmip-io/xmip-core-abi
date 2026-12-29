//! Header section 15: the one table a Preparation Step's, a Demotion's, a
//! Transformation's and a Debatch's unit cross the boundary as, with what
//! the host lends each call: the Message's context and the sink its content
//! is written to.

use super::{Reader, Slice, Str, VtableHeader};

/// What a call asks of the Message's context; header section 15.
#[repr(C)]
#[derive(Debug)]
pub struct ContentContext {
    /// The host's own context, handed back to `value`.
    pub ctx: *mut core::ffi::c_void,
    /// Called by the unit with a context property: its value as text, borrowed until
    /// `apply` returns, or `NOT_FOUND`.
    pub value: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            property: Str<'_>,
            out: *mut Str<'_>,
        ) -> i32,
    >,
}

/// Where a unit writes the content it makes; header section 15.
#[repr(C)]
#[derive(Debug)]
pub struct ContentSink {
    /// The host's own context, handed back to `write` and `part`.
    pub ctx: *mut core::ffi::c_void,
    /// Called by the unit with the next bytes it wrote, borrowed for the call.
    pub write: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, bytes: Slice<'_>) -> i32>,
    /// Called by a Debatch alone, as each Message it splits off ends.
    pub part: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void) -> i32>,
}

/// Header section 15: a unit that reads content and writes content. `open`
/// and `release` are the Promote table's, field for field.
#[repr(C)]
#[derive(Debug)]
pub struct ContentVtable {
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
    /// Called by the host, from any thread and many at once on one step, to read content
    /// and write what the unit makes of it.
    pub apply: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            step: *mut core::ffi::c_void,
            context: *const ContentContext,
            content: *const Reader,
            sink: *const ContentSink,
        ) -> i32,
    >,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_table_is_the_headers_shape() {
        let pointer = size_of::<usize>();
        assert_eq!(
            size_of::<ContentVtable>(),
            size_of::<VtableHeader>() + 3 * pointer
        );
        assert_eq!(size_of::<ContentContext>(), 2 * pointer);
        assert_eq!(size_of::<ContentSink>(), 3 * pointer);
    }
}
