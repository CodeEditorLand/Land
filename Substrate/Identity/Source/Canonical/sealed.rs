//! # Identity::Canonical::sealed: the private sealing marker
//!
//! ## Contract
//!
//! - `Sealed`: the private marker that keeps `Value` closed to this crate.
//!
//! ## Limits
//!
//! - Marker trait only; no methods.

/// The private marker that keeps `Value` closed to this crate.
pub trait Sealed {}
