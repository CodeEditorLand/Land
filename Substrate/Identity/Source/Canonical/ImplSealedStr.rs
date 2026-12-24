//! # Identity::Canonical::ImplSealedStr: str is sealable
//!
//! ## Contract
//!
//! - `impl sealed::Sealed for str`: marks `str` as a canonical value because a
//!   lockfile is text rather than a struct.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::sealed::Sealed for str {}
