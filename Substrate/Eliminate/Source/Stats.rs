//! # Eliminate::Stats: what one inlining run did
//!
//! ## Contract
//!
//! - `Struct`: the three counters of one run: `FilesProcessed` files read,
//!   `FilesModified` files rewritten and `BindingsInlined` bindings removed.
//! - `MUST` count every processed file in `FilesProcessed` (mechanism:
//!   `Eliminate::Process::Run::Fn` adds one per collected path).
//!
//! ## Limits
//!
//! - Keeps no per-file record; the totals are the whole answer.
//! - Does not detect a rewrite the caller forgot to count; the counters are
//!   summed from the per-file results.

/// The totals one inlining run reports.
#[derive(Debug, Default)]
pub struct Struct {
	/// How many files the run read.
	pub FilesProcessed:usize,

	/// How many files the run rewrote.
	pub FilesModified:usize,

	/// How many bindings the run removed.
	pub BindingsInlined:usize,
}
