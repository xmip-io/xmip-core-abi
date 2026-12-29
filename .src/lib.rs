//! The Rust binding over the Xmip module boundary.
//!
//! ADR-0012 clause 1: the normative boundary is `include/xmip_module.h` and the
//! specification beside it. This crate is clause 2 — a convenience for authors
//! who happen to write Rust. A module that declares the same `extern "C"`
//! signatures by hand is exactly as conformant, and nothing here is normative.
//!
//! Clause 4 draws the line this crate must not cross. `dyn Trait` has no stable
//! layout, so it never appears in a signature that reaches the header. The
//! traits below are Xmip-side ergonomics over a `#[repr(C)]` vtable.

// The boundary is the contract every other language reads: each item says
// what it is.
#![warn(missing_docs)]

pub mod boundaries;
pub mod descriptor;
pub mod export;
pub mod ffi;
pub mod manifest;
pub mod operate;
pub mod status_meaning;
pub mod unit;
pub mod unwind;

pub use descriptor::{
    Expectation, ModuleDescriptor, Refusal, XMIP_ABI_VERSION, XMIP_ENTRYPOINT, accepts,
    validate_module_abi,
};
pub use manifest::{
    ExecutionHostKind, ExtensionEntrypoint, ExtensionManifest, Module, ModuleCapability,
    ModuleEntrypoint, ModuleIdentity, ModuleManifest, Offline, Trusted,
};
pub use operate::{
    HealthEntry, Measurement, Operate, OperateFn, Scope, XMIP_OPERATE_ENTRYPOINT,
    XMIP_OPERATE_VERSION,
};
pub use unit::{ModuleUnit, UnitCapability, UnitDefault, UnitSetting};
pub use unwind::guarded;
