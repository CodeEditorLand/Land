//! # Eliminate::Transform: the inlining pipeline
//!
//! ## Contract
//!
//! - `Schema index:` declares the children of the inlining pipeline and owns no
//!   definition.
//! - `Run::Fn` parses with `syn`, runs the `Rewrite` `VisitMut` rewriter and
//!   renders the canonical file with `prettyplease`; `Preserve::Fn` applies
//!   span-located byte edits instead and is the default path.
//! - `MUST` make both entry points inline the same set of bindings (mechanism:
//!   one `Eligible` predicate over the shared `Find`, `Count`, `Live`, `Safe`
//!   and `Paren` rules).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Eligible` owns the decision,
//!   `Run` the reformatting path, `Preserve` the byte-preserving path.
//! - Does not order the passes; each caller states the order it runs.

pub mod Candidate;

pub mod Collect;

pub mod Count;

pub mod Edit;

pub mod Eligible;

pub mod Find;

pub mod Live;

pub mod Paren;

pub mod Preserve;

pub mod PreservePass;

pub mod Rewrite;

pub mod Run;

pub mod Safe;

pub mod Site;

pub mod Span;

pub mod Splice;

#[cfg(test)]
pub mod Test;
