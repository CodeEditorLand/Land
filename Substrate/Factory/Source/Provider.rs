//! # Factory::Provider: generic build-time value source
//!
//! ## Contract
//!
//! - A provider MUST resolve a key to token pieces via `Resolve` and report
//!   watched paths via `Watch`; Factory calls it while expanding declarations
//!   and reports paths through `Build`.
//! - An unknown key MUST return `Ok(None)` and expansion MUST refuse the `Bind`
//!   by key name; a provider error MUST be returned unchanged naming the key.
//!
//! ## Limits
//!
//! - Factory is domain-neutral; no consumer concept named here.
//! - One extension point for build-time values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Empty;

pub mod Provider;
