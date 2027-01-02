//! # LibraryStore::Runtime::Poll::Readiness: what the store says about one Element's needs

/// What the store says about one Element's needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollReadiness {
	/// True when every need is satisfied.
	pub Ready: bool,

	/// The unsatisfied needs, as `producer/kind`, with the constraint when one
	/// was stated - a refusal that names only the kind cannot say what was
	/// wrong.
	pub Waiting: Vec<String>,

	/// How many artefacts the store holds in total.
	pub Published: usize,
}

use super::*;
