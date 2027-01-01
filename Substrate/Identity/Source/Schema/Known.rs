//! # Identity::Schema::Known: the schema versions this context can read
//!
//! ## Contract
//!
//! - `Const`: the schema versions this context can read, `1` and `2`.
//!
//! ## Limits
//!
//! - Private to `Schema`; used by `Fn` and `Deserialize` alone.

/// The schema versions this context can read.
pub(super) const Const: [u32; 2] = [1, 2];
