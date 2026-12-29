//! A unit written in Rust, loadable: the entry point and the table
//! `include/xmip_module.h` declares in section 14 for a Promote unit and in
//! section 15 for one that writes content, over any [`Unit`].
//!
//! ```ignore
//! struct Upper;
//!
//! impl Unit for Upper {
//!     fn open(_stage: &str, _settings: &str) -> Result<Self, String> {
//!         Ok(Self)
//!     }
//!     fn apply(&self, call: &mut Call<'_>) -> Result<(), String> {
//!         let mut text = String::new();
//!         call.content.read_to_string(&mut text).map_err(|why| why.to_string())?;
//!         call.output.write(text.to_uppercase().as_bytes()).map_err(|why| why.to_string())
//!     }
//! }
//!
//! xmip_core_abi::export_unit!(
//!     Upper, capability = Transform, unit = "Upper", version = (0, 1, 0)
//! );
//! ```
//!
//! and the crate is built as a `cdylib`. A node opens it by its path,
//! resolves `xmip_create_module_v1`, opens a step for each entry that calls
//! the unit and hands it each Message; the unit's crate writes no `unsafe`.
//! What a unit refuses is `MALFORMED` with why in `last_error`, and a panic
//! is caught and answered as `PANIC`, never unwound into the host.

#![expect(
    unsafe_code,
    reason = "the far side of the C boundary, each block with its SAFETY comment"
)]

mod table;

use table::{apply, destroy, header, last_error, open, promote, release, text};

use core::ffi::c_void;
use std::cell::{Cell, RefCell};
use std::io::{self, Read};
use std::marker::PhantomData;

use crate::ffi::{
    ContentContext, ContentSink, ContentVtable, Host, Module, PromoteVtable, PromotionSink, Reader,
    Slice, Str, WireDescriptor, value_kind,
};
use crate::{UnitCapability, XMIP_ABI_VERSION};
/// The boundary's statuses and its one panic guard (specification section
/// 6), here so the entry point [`export_unit!`](crate::export_unit!) writes
/// in a unit's crate reaches them.
pub use crate::{ffi::status, guarded};

/// Both tables' version this export implements.
const TRAIT_MAJOR: u32 = 1;
const TRAIT_MINOR: u32 = 0;

/// A compiled unit a step entry calls: a Preparation Step's, a Promotion's,
/// a Demotion's, a Transformation's or a Debatch's.
pub trait Unit: Sized + Send + Sync + 'static {
    /// The unit opened for one step entry at `stage`, `receive`, `process`
    /// or `send`, with the entry's `settings` as one JSON object, every
    /// default filled in.
    ///
    /// # Errors
    /// Why the settings are refused.
    fn open(stage: &str, settings: &str) -> Result<Self, String>;

    /// One Message's content, from any thread, many at once.
    ///
    /// # Errors
    /// Why the content is refused, naming none of it.
    fn apply(&self, call: &mut Call<'_>) -> Result<(), String>;
}

/// What one call of a unit is lent: the content, the Message's context and
/// where what the unit makes goes.
#[derive(Debug)]
pub struct Call<'a> {
    /// The content, read a piece at a time.
    pub content: Content<'a>,
    /// The Message's context.
    pub context: Context<'a>,
    /// Where what the unit makes goes.
    pub output: Output<'a>,
}

/// The content of the Message a unit is called with.
#[derive(Debug)]
pub struct Content<'a>(&'a Reader);

impl Read for Content<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let Some(read) = self.0.read else {
            return Err(io::Error::other("the node lent no reader"));
        };
        // SAFETY: the host's reader, lent for the call this borrow is of;
        // it writes at most the buffer's own length.
        let got = unsafe { read(self.0.ctx, buffer.as_mut_ptr(), buffer.len()) };
        usize::try_from(got)
            .map_err(|_negative| io::Error::other("the node could not read the content"))
    }
}

/// The values of the Message's context.
#[derive(Debug)]
pub struct Context<'a>(Option<&'a ContentContext>);

impl Context<'_> {
    /// The value of `property` as text, or none where the Message has none:
    /// a Preparation Step, a Promotion and a Debatch are given none.
    #[must_use]
    pub fn value(&self, property: &str) -> Option<String> {
        let (context, mut out) = (self.0?, Str::empty());
        let value = context.value?;
        // SAFETY: the host's context, lent for the call this borrow is of;
        // `out` is ours.
        let answer = unsafe { value(context.ctx, Str::new(property), &raw mut out) };
        (answer == status::OK).then(|| {
            // SAFETY: lent until the call returns, and copied here.
            unsafe { text(out) }
        })
    }
}

/// A value a Promote unit hands on.
#[derive(Clone, Copy, Debug)]
pub enum Promoted<'a> {
    /// True or false.
    Bool(bool),
    /// A number, as its text.
    Number(&'a str),
    /// Text.
    Text(&'a str),
    /// Bytes.
    Binary(&'a [u8]),
}

/// Where what a unit makes goes.
#[derive(Debug)]
pub struct Output<'a> {
    sink: Sink<'a>,
    /// The first status the host refused with, which the call answers.
    refused: Cell<Option<i32>>,
}

#[derive(Debug)]
enum Sink<'a> {
    Content(&'a ContentSink),
    Promotion(&'a PromotionSink),
}

impl Output<'_> {
    /// The next bytes of the content the unit makes.
    ///
    /// # Errors
    /// The node takes no more, or the unit is a Promote unit.
    pub fn write(&self, bytes: &[u8]) -> io::Result<()> {
        let Sink::Content(sink) = self.sink else {
            return Err(io::Error::other("a Promote unit writes no content"));
        };
        let write = sink.write.ok_or(io::ErrorKind::Unsupported)?;
        // SAFETY: the host's sink, lent for the call this borrow is of, and
        // the bytes for this one.
        self.judged(unsafe { write(sink.ctx, Slice::new(bytes)) })
    }

    /// The end of a Message a Debatch splits off.
    ///
    /// # Errors
    /// The node takes no more, or the unit is no Debatch.
    pub fn part(&self) -> io::Result<()> {
        let Sink::Content(sink) = self.sink else {
            return Err(io::Error::other("a Promote unit splits nothing"));
        };
        let part = sink.part.ok_or(io::ErrorKind::Unsupported)?;
        // SAFETY: as `write`.
        self.judged(unsafe { part(sink.ctx) })
    }

    /// `value` promoted into the context property `property`.
    ///
    /// # Errors
    /// The node refuses the value, or the unit is no Promote unit.
    pub fn promote(&self, property: &str, value: Promoted<'_>) -> io::Result<()> {
        let Sink::Promotion(sink) = self.sink else {
            return Err(io::Error::other("only a Promote unit promotes"));
        };
        let promoted = sink.promoted.ok_or(io::ErrorKind::Unsupported)?;
        let (kind, bytes) = match value {
            Promoted::Bool(true) => (value_kind::BOOL, "true".as_bytes()),
            Promoted::Bool(false) => (value_kind::BOOL, "false".as_bytes()),
            Promoted::Number(text) => (value_kind::NUMBER, text.as_bytes()),
            Promoted::Text(text) => (value_kind::STRING, text.as_bytes()),
            Promoted::Binary(bytes) => (value_kind::BINARY, bytes),
        };
        // SAFETY: as `write`.
        let answer = unsafe { promoted(sink.ctx, Str::new(property), kind, Slice::new(bytes)) };
        self.judged(answer)
    }

    fn judged(&self, answer: i32) -> io::Result<()> {
        if answer == status::OK {
            return Ok(());
        }
        self.refused.set(Some(self.refused.get().unwrap_or(answer)));
        Err(io::Error::other("the node takes no more of it"))
    }
}

/// What the descriptor says of the unit.
#[derive(Clone, Copy, Debug)]
pub struct Identity {
    /// What it can be called as.
    pub capability: UnitCapability,
    /// Its name, as a step entry's `unit` names it.
    pub unit: &'static str,
    /// Its module's version.
    pub version: (u32, u32, u32),
}

/// One module instance: the two tables, of which its descriptor names one.
struct State<U> {
    promote: PromoteVtable,
    content: ContentVtable,
    unit: PhantomData<U>,
}

thread_local! {
    /// Why the last call that failed on this thread failed: lent to the
    /// host until the next that fails here.
    static FAILED: RefCell<String> = const { RefCell::new(String::new()) };
}

fn failed(answer: i32, why: String) -> i32 {
    FAILED.with_borrow_mut(|said| *said = why);
    answer
}

/// The entry point's body. [`export_unit!`](crate::export_unit!) calls it
/// from the one exported symbol.
///
/// # Safety
/// `host` and `out` must be null or valid for the call, as the header says
/// of `xmip_create_module_v1`.
pub unsafe fn create<U: Unit>(
    host: *const Host<'_>,
    out: *mut Module<'_>,
    identity: Identity,
) -> i32 {
    if host.is_null() || out.is_null() {
        return status::INVALID;
    }
    // SAFETY: host is non-null and the caller vouches for it for the call.
    if unsafe { (*host).abi_version } != XMIP_ABI_VERSION {
        return status::UNSUPPORTED;
    }
    let promotes = identity.capability == UnitCapability::Promote;
    if !promotes && !WRITES.contains(&identity.capability) {
        return status::UNSUPPORTED;
    }
    let state = Box::into_raw(Box::new(State::<U> {
        promote: PromoteVtable {
            header: header(),
            open: Some(open::<U>),
            release: Some(release::<U>),
            promote: Some(promote::<U>),
        },
        content: ContentVtable {
            header: header(),
            open: Some(open::<U>),
            release: Some(release::<U>),
            apply: Some(apply::<U>),
        },
        unit: PhantomData,
    }));
    let vtable: *const c_void = if promotes {
        // SAFETY: the state was just made and lives until `destroy`.
        unsafe { (&raw const (*state).promote).cast() }
    } else {
        // SAFETY: as above.
        unsafe { (&raw const (*state).content).cast() }
    };
    let (module_major, module_minor, module_patch) = identity.version;
    // SAFETY: out is non-null and the caller vouches for it for the call.
    unsafe {
        *out = Module {
            descriptor: WireDescriptor {
                abi_version: XMIP_ABI_VERSION,
                provider: Str::new(identity.unit),
                module: Str::new(identity.capability.word()),
                standard: Str::new(identity.unit),
                trait_major: TRAIT_MAJOR,
                trait_minor: TRAIT_MINOR,
                module_major,
                module_minor,
                module_patch,
            },
            state: state.cast(),
            vtable,
            last_error: Some(last_error),
            destroy: Some(destroy::<U>),
        };
    }
    status::OK
}

/// What a unit exported here can be called as beside `promote`.
const WRITES: [UnitCapability; 4] = [
    UnitCapability::Prepare,
    UnitCapability::Demote,
    UnitCapability::Transform,
    UnitCapability::Debatch,
];

/// Export a unit: the one symbol a node resolves, `xmip_create_module_v1`,
/// over a [`Unit`], named by what it can be called as, its name and its
/// module's version.
#[macro_export]
macro_rules! export_unit {
    ($unit:ty, capability = $capability:ident, unit = $name:literal,
     version = ($major:literal, $minor:literal, $patch:literal)) => {
        /// The module's entry point, header section 1.
        ///
        /// # Safety
        /// Called by a host across the C boundary; see
        /// `xmip_core_abi::export::create`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn xmip_create_module_v1(
            host: *const $crate::ffi::Host<'_>,
            out: *mut $crate::ffi::Module<'_>,
        ) -> i32 {
            // Nothing unwinds into the host (specification section 6).
            $crate::export::guarded($crate::export::status::PANIC, || {
                let identity = $crate::export::Identity {
                    capability: $crate::UnitCapability::$capability,
                    unit: $name,
                    version: ($major, $minor, $patch),
                };
                // SAFETY: the host's pointers are passed through unchanged.
                unsafe { $crate::export::create::<$unit>(host, out, identity) }
            })
        }
    };
}
