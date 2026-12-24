//! # Eliminate::Transform: the inlining pipeline
//!
//! ## Contract
//!
//! - `Schema index:` declares the children of the inlining pipeline and owns no
//!   definition.
//! - `Apply::Run::Fn` parses with `syn`, runs the `Apply::Rewrite` `VisitMut`
//!   rewriter and renders the canonical file with `prettyplease`;
//!   `Apply::Preserve::Fn` applies span-located byte edits instead and is the
//!   default path.
//! - `MUST` make both entry points inline the same set of bindings (mechanism:
//!   one `Decide::Eligible` predicate over the shared `Locate::Find`,
//!   `Analyze::Count`, `Analyze::Live::Fn::Fn`, `Analyze::Safe::Fn::Fn` and
//!   `Decide::Paren` rules).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Decide::Eligible` owns the
//!   decision, `Apply::Run` the reformatting path, `Apply::Preserve` the
//!   byte-preserving path.
//! - Does not order the passes; each caller states the order it runs.

pub mod Analyze;

pub mod Apply;

pub mod Decide;

pub mod Locate;

#[cfg(test)]
pub mod Test;
