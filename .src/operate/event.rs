//! Header section 11: Events, subscribed from any language (ADR-0065).
//!
//! A program subscribes with a filter and gets a handle, drains it or is
//! called back, and unsubscribes; it may publish an Event of its own. The
//! runtime's library forwards every call to `xmip-core-event` — the one
//! matching rule, the authorization gate, the hub and the audit are
//! there — and each language binds these shapes once. Declarations only;
//! the runtime's tests fail to compile if an export drifts from them.

use core::marker::{PhantomData, PhantomPinned};

use crate::ffi::Str;

use super::Scope;

/// `xmip_event_subscribe_v1`.
pub const SUBSCRIBE_ENTRYPOINT: &str = "xmip_event_subscribe_v1";
/// `xmip_event_next_v1`.
pub const NEXT_ENTRYPOINT: &str = "xmip_event_next_v1";
/// `xmip_event_batch_free_v1`.
pub const BATCH_FREE_ENTRYPOINT: &str = "xmip_event_batch_free_v1";
/// `xmip_event_listen_v1`.
pub const LISTEN_ENTRYPOINT: &str = "xmip_event_listen_v1";
/// `xmip_event_unsubscribe_v1`.
pub const UNSUBSCRIBE_ENTRYPOINT: &str = "xmip_event_unsubscribe_v1";
/// `xmip_event_publish_v1`.
pub const PUBLISH_ENTRYPOINT: &str = "xmip_event_publish_v1";
/// `xmip_event_authorize_v1`.
pub const AUTHORIZE_ENTRYPOINT: &str = "xmip_event_authorize_v1";
/// `xmip_event_batch_unheard_v1`.
pub const BATCH_UNHEARD_ENTRYPOINT: &str = "xmip_event_batch_unheard_v1";
/// `xmip_event_unheard_v1`.
pub const UNHEARD_ENTRYPOINT: &str = "xmip_event_unheard_v1";
/// `xmip_event_subscriptions_v1`.
pub const EVENT_SUBSCRIPTIONS_ENTRYPOINT: &str = "xmip_event_subscriptions_v1";
/// `xmip_event_subscription_act_v1`.
pub const EVENT_SUBSCRIPTION_ACT_ENTRYPOINT: &str = "xmip_event_subscription_act_v1";
/// `xmip_publication_event_subscriptions_v1`.
pub const PUBLICATION_EVENT_SUBSCRIPTIONS_ENTRYPOINT: &str =
    "xmip_publication_event_subscriptions_v1";

/// Header section 11, `XmipAction`: the stage whose action completed.
pub mod action {
    /// `XMIP_ACTION_RECEIVE`: a Receive action completed.
    pub const RECEIVE: i32 = 0;
    /// `XMIP_ACTION_PROCESS`: a Process action completed.
    pub const PROCESS: i32 = 1;
    /// `XMIP_ACTION_SEND`: a Send action completed.
    pub const SEND: i32 = 2;
}

/// Header section 11, `XmipOutcome`: how it ended.
pub mod outcome {
    /// `XMIP_OUTCOME_SUCCESS`: it did what it was asked.
    pub const SUCCESS: i32 = 0;
    /// `XMIP_OUTCOME_FAILURE`: it could not, and said why.
    pub const FAILURE: i32 = 1;
    /// `XMIP_OUTCOME_REJECTION`: a gate refused it: authentication, authorization, a contract.
    pub const REJECTION: i32 = 2;
    /// `XMIP_OUTCOME_WAITING`: it waits for something outside it, a human or a correlated
    /// Message.
    pub const WAITING: i32 = 3;
    /// `XMIP_OUTCOME_PAUSE`: an operator paused it.
    pub const PAUSE: i32 = 4;
    /// `XMIP_OUTCOME_TIMEOUT`: it ran out of time.
    pub const TIMEOUT: i32 = 5;
    /// `XMIP_OUTCOME_EXHAUSTED_RETRIES`: the resilience guards gave up on it.
    pub const EXHAUSTED_RETRIES: i32 = 6;
    /// `XMIP_OUTCOME_DISMISSAL`: an operator dismissed it.
    pub const DISMISSAL: i32 = 7;
}

/// Header section 11, `XmipEvent`. Every string borrows from the batch it
/// came in, or from the caller for a publish; an identifier is a UUID in
/// 8-4-4-4-12 form, empty where there is none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Event<'a> {
    /// The Event's own UUID; a publish that leaves it empty has one minted.
    pub id: Str<'a>,
    /// Its type, `type` in the header; a publish may not leave it empty.
    pub kind: Str<'a>,
    /// When it happened; 0 in a publish is now.
    pub time_unix_nanos: i64,
    /// The stage whose action completed, an [`action`] value.
    pub action: i32,
    /// How it ended, an [`outcome`] value.
    pub outcome: i32,
    /// Where it happened, a Xmip URI; a publish may not leave it empty.
    pub scope: Scope<'a>,
    /// The Journey it belongs to; empty where none exists.
    pub journey: Str<'a>,
    /// The Message it concerns, a reference, never the payload; empty for none.
    pub message: Str<'a>,
    /// The Stream it concerns, a reference, never the payload; empty for none.
    pub stream: Str<'a>,
    /// The Endpoint it happened at; empty for none.
    pub endpoint: Str<'a>,
    /// The Module involved; empty for none.
    pub module: Str<'a>,
    /// The artifact involved; empty for none.
    pub artifact: Str<'a>,
    /// The UUID of the Party it is about; empty for none.
    pub party: Str<'a>,
    /// `diagnostics_len` strings, name then value.
    pub diagnostics: *const Str<'a>,
    /// How many strings `diagnostics` holds; always even.
    pub diagnostics_len: usize,
}

/// Header section 11, `XmipEventFilter`. An empty list or string is any.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EventFilter<'a> {
    /// The Event types it takes, `types_len` of them.
    pub types: *const Str<'a>,
    /// How many types `types` holds; 0 for any.
    pub types_len: usize,
    /// The outcomes it takes, [`outcome`] values, `outcomes_len` of them.
    pub outcomes: *const i32,
    /// How many outcomes `outcomes` holds; 0 for any.
    pub outcomes_len: usize,
    /// The scope an Event must have happened at or beneath, a Xmip URI.
    pub scope: Scope<'a>,
    /// The UUID of the Party an Event must be about.
    pub party: Str<'a>,
}

/// An open subscription, opaque.
#[repr(C)]
#[derive(Debug)]
pub struct EventSubscription {
    _private: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

/// A drained batch of Events, opaque; the Events borrow from it.
#[repr(C)]
#[derive(Debug)]
pub struct EventBatch {
    _private: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

/// `xmip_event_subscribe_v1`: this process subscribes to what `filter`
/// asks for through a queue of `capacity` (0: the default), as the Party
/// the account it runs as proves to be among the Parties of the node
/// serving in it — no argument names a Party, and a caller no Party holds
/// is refused `XMIP_E_AUTH` in `said`; its deliveries are audited as
/// `program`'s, in `directory` when stated.
pub type SubscribeFn = unsafe extern "C" fn(
    program: Str<'_>,
    directory: Str<'_>,
    filter: *const EventFilter<'_>,
    capacity: usize,
    out: *mut *mut EventSubscription,
    said: *mut u8,
    said_cap: usize,
    said_len: *mut usize,
) -> i32;

/// `xmip_event_next_v1`: up to `max` Events, waiting up to `timeout_ms`.
pub type NextFn = unsafe extern "C" fn(
    subscription: *mut EventSubscription,
    timeout_ms: u32,
    max: usize,
    out_batch: *mut *mut EventBatch,
    out_events: *mut *const Event<'_>,
    out_len: *mut usize,
    out_refused: *mut u64,
) -> i32;

/// `xmip_event_batch_free_v1`.
pub type BatchFreeFn = unsafe extern "C" fn(batch: *mut EventBatch);

/// `XmipEventCallback`: one Event, valid for the call.
pub type Callback = unsafe extern "C" fn(context: *mut core::ffi::c_void, event: *const Event<'_>);

/// `xmip_event_listen_v1`: as subscribe, calling `callback` for each Event
/// on a thread of the runtime's.
pub type ListenFn = unsafe extern "C" fn(
    program: Str<'_>,
    directory: Str<'_>,
    filter: *const EventFilter<'_>,
    capacity: usize,
    callback: Callback,
    context: *mut core::ffi::c_void,
    out: *mut *mut EventSubscription,
    said: *mut u8,
    said_cap: usize,
    said_len: *mut usize,
) -> i32;

/// `xmip_event_unsubscribe_v1`.
pub type UnsubscribeFn = unsafe extern "C" fn(subscription: *mut EventSubscription);

/// `xmip_event_publish_v1`: an Event of the caller's, handed to every
/// matching subscription; how many took it.
pub type PublishFn =
    unsafe extern "C" fn(event: *const Event<'_>, out_delivered: *mut usize) -> i32;

/// Header section 11, `XmipEventDecision`: what the hosting program's policy
/// answers of one attempt to subscribe.
pub mod decision {
    /// `XMIP_EVENT_DENY`: the policy refuses the attempt.
    pub const DENY: i32 = -1;
    /// `XMIP_EVENT_NO_OPINION`: the policy says nothing, which is a refusal until one allows.
    pub const NONE: i32 = 0;
    /// `XMIP_EVENT_ALLOW`: the policy allows the attempt.
    pub const ALLOW: i32 = 1;
}

/// `XmipEventAuthorizerFn`: the hosting program's policy, asked of one
/// attempt with the Party, mechanism and value of the accountable identity
/// and the attempt's artifact and Contract; a decision.
pub type Authorizer = unsafe extern "C" fn(
    context: *mut core::ffi::c_void,
    party: Str<'_>,
    mechanism: Str<'_>,
    value: Str<'_>,
    artifact: Str<'_>,
    contract: Str<'_>,
) -> i32;

/// `xmip_event_authorize_v1`: hand the process's hub `decide` as its policy,
/// or none for null.
pub type AuthorizeFn =
    unsafe extern "C" fn(decide: Option<Authorizer>, context: *mut core::ffi::c_void) -> i32;

/// `xmip_event_batch_unheard_v1`: the members of the cluster not heard when
/// `batch` was drained, and whether that changed since the drain before,
/// as JSON.
pub type BatchUnheardFn = unsafe extern "C" fn(
    batch: *const EventBatch,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// `xmip_event_unheard_v1`: the members of the cluster this process's hub
/// does not hear now, as JSON.
pub type UnheardFn = unsafe extern "C" fn(out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

/// `xmip_event_subscriptions_v1`: this process's hub's Event subscriptions,
/// each at `node`, as JSON.
pub type EventSubscriptionsFn =
    unsafe extern "C" fn(node: Scope<'_>, out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

/// `xmip_event_subscription_act_v1`: the Event subscription type's action
/// `action` (section 30) - Pause, Resume or Remove - on Event subscription
/// `id` in this process's hub, by `who`; what came of it in `said`.
pub type EventSubscriptionActFn = unsafe extern "C" fn(
    id: u64,
    action: u32,
    who: Str<'_>,
    said: *mut u8,
    said_cap: usize,
    said_len: *mut usize,
) -> i32;

/// `xmip_publication_event_subscriptions_v1`: the Event subscriptions a
/// read publication carries, as JSON.
pub type PublicationEventSubscriptionsFn = unsafe extern "C" fn(
    publication: *const super::publication::Publication,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = include_str!("../../include/xmip_operate.h");

    /// `NAME = value,` in the header, as an integer.
    fn enumerator(name: &str) -> i64 {
        HEADER
            .lines()
            .map(str::trim)
            .find_map(|line| {
                let rest = line.strip_prefix(name)?.trim_start().strip_prefix('=')?;
                rest.trim().trim_end_matches(',').parse().ok()
            })
            .unwrap_or_else(|| panic!("{name} is not in xmip_operate.h"))
    }

    #[test]
    fn every_entrypoint_matches_the_header() {
        for (define, name) in [
            ("XMIP_EVENT_SUBSCRIBE_ENTRYPOINT", SUBSCRIBE_ENTRYPOINT),
            ("XMIP_EVENT_NEXT_ENTRYPOINT", NEXT_ENTRYPOINT),
            ("XMIP_EVENT_BATCH_FREE_ENTRYPOINT", BATCH_FREE_ENTRYPOINT),
            ("XMIP_EVENT_LISTEN_ENTRYPOINT", LISTEN_ENTRYPOINT),
            ("XMIP_EVENT_UNSUBSCRIBE_ENTRYPOINT", UNSUBSCRIBE_ENTRYPOINT),
            ("XMIP_EVENT_PUBLISH_ENTRYPOINT", PUBLISH_ENTRYPOINT),
            ("XMIP_EVENT_AUTHORIZE_ENTRYPOINT", AUTHORIZE_ENTRYPOINT),
            (
                "XMIP_EVENT_BATCH_UNHEARD_ENTRYPOINT",
                BATCH_UNHEARD_ENTRYPOINT,
            ),
            ("XMIP_EVENT_UNHEARD_ENTRYPOINT", UNHEARD_ENTRYPOINT),
            (
                "XMIP_EVENT_SUBSCRIPTIONS_ENTRYPOINT",
                EVENT_SUBSCRIPTIONS_ENTRYPOINT,
            ),
            (
                "XMIP_EVENT_SUBSCRIPTION_ACT_ENTRYPOINT",
                EVENT_SUBSCRIPTION_ACT_ENTRYPOINT,
            ),
            (
                "XMIP_PUBLICATION_EVENT_SUBSCRIPTIONS_ENTRYPOINT",
                PUBLICATION_EVENT_SUBSCRIPTIONS_ENTRYPOINT,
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
    fn every_action_and_outcome_matches_the_header() {
        for (name, value) in [
            ("XMIP_ACTION_RECEIVE", action::RECEIVE),
            ("XMIP_ACTION_PROCESS", action::PROCESS),
            ("XMIP_ACTION_SEND", action::SEND),
            ("XMIP_OUTCOME_SUCCESS", outcome::SUCCESS),
            ("XMIP_OUTCOME_FAILURE", outcome::FAILURE),
            ("XMIP_OUTCOME_REJECTION", outcome::REJECTION),
            ("XMIP_OUTCOME_WAITING", outcome::WAITING),
            ("XMIP_OUTCOME_PAUSE", outcome::PAUSE),
            ("XMIP_OUTCOME_TIMEOUT", outcome::TIMEOUT),
            ("XMIP_OUTCOME_EXHAUSTED_RETRIES", outcome::EXHAUSTED_RETRIES),
            ("XMIP_OUTCOME_DISMISSAL", outcome::DISMISSAL),
            ("XMIP_EVENT_DENY", decision::DENY),
            ("XMIP_EVENT_NO_OPINION", decision::NONE),
            ("XMIP_EVENT_ALLOW", decision::ALLOW),
        ] {
            assert_eq!(i64::from(value), enumerator(name), "{name}");
        }
    }

    #[test]
    fn the_event_is_a_plain_c_layout() {
        // Ten strings, a time, two ints, a pointer and a length: what C
        // computes for the header's struct on a 64-bit or 32-bit target.
        let pointer = size_of::<usize>();
        let strings = 10 * size_of::<Str<'_>>();
        let ints = 8 + 4 + 4;
        assert_eq!(size_of::<Event<'_>>(), strings + ints + 2 * pointer);
        assert_eq!(
            size_of::<EventFilter<'_>>(),
            2 * size_of::<Str<'_>>() + 4 * pointer
        );
    }
}
