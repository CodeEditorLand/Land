//! # Composite::Version: a small, pure version value
//!
//! ## Contract
//!
//! - A `Version` has `Major`, `Minor` and an optional `Patch`.
//! - `Parse` MUST accept only canonical decimal `major.minor` or
//!   `major.minor.patch`; it MUST refuse empty, non-numeric, signed,
//!   whitespace, over-long and leading-zero forms.
//! - `Text` MUST emit the canonical form and `Parse(&Text)` MUST reproduce the
//!   same value; `Digest` is SHA-256 over `Text`.
//! - `Check` MUST accept every value whose text round-trips.
//! - Ordering MUST compare `(Major, Minor, Patch.unwrap_or(0))`; so `0.1` and
//!   `0.1.0` compare equal while preserving their distinct text.
//! - `Compatible_With` treats `self` as the consumer's required version and its
//!   argument as the provider's offered version: compatible iff the major is
//!   equal and the consumer minor is lower, or both minor and patch are not
//!   greater. A newer minor is assumed backward compatible within a major; a
//!   different major is incompatible.
//!
//! ## Limits
//!
//! - Numeric components only; no pre-release or build metadata.
//! - Pure value: no registry, feature negotiation or I/O.

pub mod Version;

pub mod Parse_Part;
