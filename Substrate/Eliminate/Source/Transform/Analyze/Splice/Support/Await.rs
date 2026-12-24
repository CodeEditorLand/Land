//! # Eliminate::Transform::Analyze::Splice::Support::Await: await-position helpers
//!
//! ## Contract
//!
//! - Declares `AwaitCheck`, `AwaitFinder`, `Awaiting`, `AwaitingOutside` and
//!   `ContainsAwait`; each child owns one await concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod AwaitCheck;

pub(in super::super) mod AwaitFinder;

pub(in super::super) mod Awaiting;

pub(in super::super) mod AwaitingOutside;

pub(in super::super) mod ContainsAwait;
