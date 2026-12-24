//! # Eliminate::Transform::Analyze: the predicates over one candidate
//!
//! ## Contract
//!
//! - `Count::Fn`: how often a name is read, with closure/loop/move flags.
//! - `Live::Fn::Fn`/`Live::AtUse::Fn`/`Live::CollidesBefore::Fn`: whether a
//!   free variable is still live at the use site.
//! - `Safe::Fn::Fn`/`Safe::Pure::Fn`/`Safe::Movable::Fn`/`Safe::Crossable::Fn`/
//!   `Safe::Quiet::Fn`: the size and purity predicates.
//! - `Splice::Fn`: whether one read may receive the initialiser.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Count;

pub mod Live;

pub mod Safe;

pub mod Splice;
