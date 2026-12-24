//! # Eliminate::Transform::Apply: the rewriters that apply one decision
//!
//! ## Contract
//!
//! - `Run::Fn`: parse, rewrite to a fixed point and render with
//!   `prettyplease`.
//! - `Preserve::Fn`/`Preserve::Counted::Fn`: apply span-located byte edits and
//!   keep the author's formatting.
//! - `PreservePass::Fn`: one byte-preserving pass.
//! - `Rewrite::Fn`: the `VisitMut` rewriter used by `Run`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Preserve;

pub mod PreservePass;

pub mod Rewrite;

pub mod Run;
