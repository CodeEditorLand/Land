//! # Identity::Canonical::ImplValueStr: str is a canonical value
//!
//! ## Contract
//!
//! - `impl Value for str`: a lockfile is text rather than a struct.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::Value for str {}
