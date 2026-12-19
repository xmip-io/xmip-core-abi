//! Link traffic extensions without changing the existing link array's layout.

use super::Publication;

/// Section 8's measurements, in exactly the same order as the link array.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkTraffic {
    /// 1 when the link's volume and rate count actual Journeys, else 0.
    pub journeys: u8,
    /// 1 when the payload byte count is measured, else 0.
    pub has_bytes: u8,
    /// 1 when an interval gives a payload byte rate, else 0.
    pub has_rate: u8,
    /// 1 when an interval gives the link's Journey rate, else 0.
    pub has_journey_rate: u8,
    /// 1 when the external link counts Streams.
    pub streams: u8,
    /// 1 when an interval gives the link's Stream rate.
    pub has_stream_rate: u8,
    /// Measured payload bytes, meaningful only with `has_bytes`.
    pub payload_bytes: u64,
    /// Measured payload bytes per second, meaningful only with `has_rate`.
    pub payload_rate: f64,
}

/// Section 8's link-traffic array export.
pub const TRAFFIC_ENTRYPOINT: &str = "xmip_publication_link_traffic_v1";

/// Read measurements in the same order as the link array, using its fill contract.
pub type LinkTrafficFn = unsafe extern "C" fn(
    publication: *const Publication,
    out: *mut LinkTraffic,
    cap: usize,
    out_len: *mut usize,
) -> i32;
