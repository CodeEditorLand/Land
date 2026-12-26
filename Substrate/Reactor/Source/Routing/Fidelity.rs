//! # Reactor::Routing::Fidelity: declared semantic strength of a route

/// How closely a candidate route preserves the required observable semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Fidelity {

	/// The route cannot preserve the contract and must never be selected.
	Incompatible,

	/// The route is declared, but semantic equivalence has not been verified.
	Unverified,

	/// The route works with an explicit, observable reduction in behaviour.
	Degraded,

	/// A different implementation preserves the same observable contract.
	Equivalent,

	/// The implementation is the same semantic path as the reference contract.
	Exact,
}

impl Fidelity {

	/// Numeric strength used for requirement checks.
	pub const fn rank(self) -> u8 {
		match self {
			Self::Incompatible => 0,

			Self::Unverified => 1,

			Self::Degraded => 2,

			Self::Equivalent => 3,

			Self::Exact => 4,
		}
	}

	/// Whether this fidelity meets `required`.
	pub const fn satisfies(self, required:Self) -> bool {
		self.rank() >= required.rank()
	}

	/// Whether this fidelity counts as feature parity.
	pub const fn counts_as_parity(self) -> bool {
		matches!(self, Self::Exact | Self::Equivalent)
	}

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Incompatible => "Incompatible",

			Self::Unverified => "Unverified",

			Self::Degraded => "Degraded",

			Self::Equivalent => "Equivalent",

			Self::Exact => "Exact",
		}
	}
}
