//! # Reactor::Conformance::OracleKind: what a suite's checks can prove

/// The kind of oracle that produced a suite's checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OracleKind {

	/// Routing, schema or coverage invariants: proves structure, never
	/// behaviour, and can never grant `Exact` on its own.
	Structural,

	/// Differential or behavioural comparison against a reference
	/// implementation: the only oracle that can grant `Exact`.
	Behavioural,
}

impl OracleKind {

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Structural => "Structural",

			Self::Behavioural => "Behavioural",
		}
	}

	/// Whether a suite of this kind may grant `Exact` fidelity.
	pub const fn can_certify_exact(self) -> bool {
		matches!(self, Self::Behavioural)
	}
}
