//! # Identity::Render::Width: how much of a build key a projection shows
//!
//! ## Contract
//!
//! - `Const`: the number of hexadecimal characters a projection shows of the
//!   build key.
//!
//! ## Limits
//!
//! - Private to `Render`; used by `Short` alone.

/// How many hexadecimal characters a projection shows of the build key.
pub(super) const Const: usize = 12;
