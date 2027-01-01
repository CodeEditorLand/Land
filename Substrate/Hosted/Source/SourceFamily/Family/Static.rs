//! # Hosted::SourceFamily::Family::Static: static witness family name
//!
//! ## Contract
//!
//! - `Const`: the declared `Static` family name.
//!
//! ## Limits
//!
//! - A label only; classification lives in `Classify::Fn`.

/// Static witness family (`Policy.json` / `Unobservable.json`).
pub const Const: &str = "Static";
