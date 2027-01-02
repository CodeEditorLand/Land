//! # Hosted::ExtensionCompatibility::Answer: typed compatibility answer and refusal shapes
//!
//! ## Contract
//!
//! - `Compatibility::Enum` with method leaves `Combine`, `Is_Compatible`,
//!   `Refuse` and `Refusals`: the typed answer is either `Compatible` or
//!   `Refused(Vec<Refusal>)`; `Refuse` wraps one reason and `Combine`
//!   concatenates their refusal reasons.
//! - `Refusal::Enum` with the `ImplDisplay` leaf: one typed refusal reason for
//!   every rule domain (engine range, product version, manifest field, version,
//!   platform, proposal, dependency and pin), rendered as one human-readable
//!   message naming the offending value.
//!
//! ## Limits
//!
//! - Pure value shapes; no rule evaluation lives here.

pub mod Compatibility;

pub mod Refusal;
