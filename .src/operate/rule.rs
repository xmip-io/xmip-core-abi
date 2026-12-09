//! Header section 7: the rules a surface calls instead of keeping its own.
//! Each is a separate optional symbol the runtime exports, a thin forwarder
//! into the crate that owns the rule; none reads the snapshot.

use super::{HealthEntry, Scope};
use crate::ffi::Str;

/// `node::Scope::contains`.
pub const SCOPE_CONTAINS_ENTRYPOINT: &str = "xmip_scope_contains_v1";
/// `node::wildcard::matches`.
pub const SCOPE_MATCHES_ENTRYPOINT: &str = "xmip_scope_matches_v1";
/// `node::Scope::segments`.
pub const SCOPE_PARTS_ENTRYPOINT: &str = "xmip_scope_parts_v1";
/// `node::Scope::node` and `node::Scope::stage`.
pub const SCOPE_NODE_ENTRYPOINT: &str = "xmip_scope_node_v1";
/// `node::Stage::WORDS`.
pub const STAGE_WORDS_ENTRYPOINT: &str = "xmip_stage_words_v1";
/// `node::NodeRole::WORDS`.
pub const ROLE_WORDS_ENTRYPOINT: &str = "xmip_role_words_v1";
/// `node::NodeRole::declared`.
pub const ROLE_DECLARED_ENTRYPOINT: &str = "xmip_role_declared_v1";
/// `node::NodeRole::stages`.
pub const ROLE_STAGES_ENTRYPOINT: &str = "xmip_role_stages_v1";
/// `node::NodeRole::purpose`.
pub const ROLE_PURPOSE_ENTRYPOINT: &str = "xmip_role_purpose_v1";
/// `observe::Health::word`.
pub const HEALTH_WORD_ENTRYPOINT: &str = "xmip_health_word_v1";
/// `observe::Health::color`.
pub const HEALTH_COLOR_ENTRYPOINT: &str = "xmip_health_color_v1";
/// `observe::Health::meaning`: what a mood means.
pub const HEALTH_MEANING_ENTRYPOINT: &str = "xmip_health_meaning_v1";
/// `observe::Health::named`.
pub const HEALTH_NAMED_ENTRYPOINT: &str = "xmip_health_named_v1";
/// `observe::Standing::worst_first`.
pub const HEALTH_ORDER_ENTRYPOINT: &str = "xmip_health_order_v1";
/// `observe::Health::rolled`.
pub const HEALTH_ROLLED_ENTRYPOINT: &str = "xmip_health_rolled_v1";
/// `observe::Counted::word`.
pub const COUNTED_WORD_ENTRYPOINT: &str = "xmip_counted_word_v1";
/// `observe::Figure::of`'s description: what a figure means.
pub const COUNTED_MEANING_ENTRYPOINT: &str = "xmip_counted_meaning_v1";
/// `observe::Counted::at`.
pub const STAGE_COUNTED_ENTRYPOINT: &str = "xmip_stage_counted_v1";
/// `node::Stage::pausable`.
pub const STAGE_PAUSABLE_ENTRYPOINT: &str = "xmip_stage_pausable_v1";
/// `node::Stage::location`.
pub const STAGE_LOCATION_ENTRYPOINT: &str = "xmip_stage_location_v1";
/// `node::Stage::title`.
pub const STAGE_TITLE_ENTRYPOINT: &str = "xmip_stage_title_v1";
/// `observe::capability::declared`.
pub const CAPABILITY_PUBLISHED_ENTRYPOINT: &str = "xmip_capability_published_v1";
/// `node::Capability::from_entry`.
pub const CAPABILITY_ENTRY_ENTRYPOINT: &str = "xmip_capability_entry_v1";

/// Whether `candidate` is `scope` or beneath it; `out_contains` 1 or 0.
pub type ScopeContainsFn =
    unsafe extern "C" fn(scope: Scope<'_>, candidate: Scope<'_>, out_contains: *mut u8) -> i32;

/// Whether `candidate` is what `pattern` names by the one wildcard;
/// `out_matches` 1 or 0.
pub type ScopeMatchesFn =
    unsafe extern "C" fn(candidate: Scope<'_>, pattern: Str<'_>, out_matches: *mut u8) -> i32;

/// A scope's segments, borrowed from `scope`, in the fill shape.
pub type ScopePartsFn = for<'a> unsafe extern "C" fn(
    scope: Scope<'a>,
    out: *mut Str<'a>,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// The node a scope is on (borrowed from `scope`) and its stage there
/// (static), each empty where there is none.
pub type ScopeNodeFn = for<'a> unsafe extern "C" fn(
    scope: Scope<'a>,
    out_node: *mut Str<'a>,
    out_stage: *mut Str<'static>,
) -> i32;

/// The stage words, static, in the fill shape.
pub type StageWordsFn =
    unsafe extern "C" fn(out: *mut Str<'static>, cap: usize, out_len: *mut usize) -> i32;

/// The role words, static, in the fill shape.
pub type RoleWordsFn =
    unsafe extern "C" fn(out: *mut Str<'static>, cap: usize, out_len: *mut usize) -> i32;

/// A declaration's roles, or its refusal written as UTF-8.
pub type RoleDeclaredFn = unsafe extern "C" fn(
    declared: Str<'_>,
    roles: *mut Str<'static>,
    cap: usize,
    out_len: *mut usize,
    refusal: *mut u8,
    refusal_cap: usize,
    refusal_len: *mut usize,
) -> i32;

/// The stages a role serves, static, in the fill shape.
pub type RoleStagesFn = unsafe extern "C" fn(
    role: Str<'_>,
    out: *mut Str<'static>,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// What a node declaring `declared` is for, or the refusal, written as
/// UTF-8, its true length in `out_len`.
pub type RolePurposeFn =
    unsafe extern "C" fn(declared: Str<'_>, out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

/// A mood's word or color name, static.
pub type HealthTextFn = unsafe extern "C" fn(health: i32, out: *mut Str<'static>) -> i32;

/// The mood a word names.
pub type HealthNamedFn = unsafe extern "C" fn(word: Str<'_>, out: *mut i32) -> i32;

/// Many entries worst first, as their positions.
pub type HealthOrderFn =
    unsafe extern "C" fn(entries: *const HealthEntry<'_>, len: usize, out_order: *mut usize) -> i32;

/// What a parent shows over a mood: Fine or Holding.
pub type HealthRolledFn = unsafe extern "C" fn(health: i32, out: *mut i32) -> i32;

/// A counted kind's word or its figure's meaning, static.
pub type CountedTextFn = unsafe extern "C" fn(counted: i32, out: *mut Str<'static>) -> i32;

/// The kind a stage counts.
pub type StageCountedFn = unsafe extern "C" fn(stage: Str<'_>, out: *mut i32) -> i32;

/// Whether a stage may be paused; `out` 1 or 0.
pub type StagePausableFn = unsafe extern "C" fn(stage: Str<'_>, out: *mut u8) -> i32;

/// What a thing at a stage is called, static.
pub type StageLocationFn = unsafe extern "C" fn(stage: Str<'_>, out: *mut Str<'static>) -> i32;

/// A stage's title, what a person reads, static.
pub type StageTitleFn = unsafe extern "C" fn(stage: Str<'_>, out: *mut Str<'static>) -> i32;

/// The capability a node published: its name (borrowed from `scope`),
/// its roles, its Node capabilities (borrowed from `evidence`), or its
/// refusal.
pub type CapabilityPublishedFn = for<'a, 'e> unsafe extern "C" fn(
    scope: Scope<'a>,
    evidence: Str<'e>,
    out_node: *mut Str<'a>,
    roles: *mut Str<'static>,
    cap: usize,
    out_len: *mut usize,
    capabilities: *mut Str<'e>,
    capabilities_cap: usize,
    capabilities_len: *mut usize,
    refusal: *mut u8,
    refusal_cap: usize,
    refusal_len: *mut usize,
) -> i32;

/// A run's entry for a node: its name (borrowed from `entry`), its
/// roles, or its refusal.
pub type CapabilityEntryFn = for<'a> unsafe extern "C" fn(
    entry: Str<'a>,
    out_node: *mut Str<'a>,
    roles: *mut Str<'static>,
    cap: usize,
    out_len: *mut usize,
    refusal: *mut u8,
    refusal_cap: usize,
    refusal_len: *mut usize,
) -> i32;
