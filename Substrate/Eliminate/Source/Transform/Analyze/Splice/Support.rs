//! # Eliminate::Transform::Analyze::Splice::Support: private helper category router
//!
//! ## Contract
//!
//! - Declares the private helper categories `Await`, `Effect` and `Value` used
//!   by `Splice::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Await;

pub(super) mod Effect;

pub(super) mod Value;
