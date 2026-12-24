//! # Identity::Canonical: the one byte string a digest is taken over
//!
//! ## Contract
//!
//! - `Value`: the sealed trait for values this context may seal.
//! - `Fn::Fn(Profile, &Each) -> String`: the canonical serialisation of one
//!   sealed value under `Declared` (compact declaration-order JSON) or `Sorted`
//!   (compact JSON with sorted object keys).
//! - `MUST` keep `Value` closed to the identity record, source snapshot,
//!   configuration and `str` (mechanism: `sealed::Sealed` supertrait).
//! - Refuses an arbitrary `Serialize`, a map, a float or byte array, a `Result`
//!   and a second format (mechanism: sealed trait and `String` return).
//!
//! ## Limits
//!
//! - Does not return a `Result`; the sealed values are fixed structs whose
//!   serialisation is treated as infallible.
//! - Does not produce a pretty or human-readable form; a projection is built
//!   from this string rather than beside it.
//!
//! Because: a digest over a hand-assembled string drifts when a field is
//! renamed, a key is reordered or a separator differs in another language,
//! and both sides still produce 64 characters.
//!
//! Implementation detail: `sealed::Sealed` is the trait that keeps `Value`
//! closed, and the `str` implementation is a child because a lockfile is text
//! rather than a struct.
//!
//! Schema index: this file holds `Canonical::Value` and declares its children.

pub mod Fn;

pub mod ImplSealedStr;

pub mod ImplValueStr;

pub mod sealed;

/// A value this context may seal.
pub trait Value: Serialize + sealed::Sealed {}

use serde::Serialize;
