//! # Reactor::Conformance::Check: one named conformance observation

use super::Verdict;

/// One named case of one surface in one family and its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {

	/// Case name, unique within a suite's surface.
	pub name:String,

	/// Surface under test, e.g. a wire, method or event name.
	pub surface:String,

	/// Domain family the surface belongs to, e.g. `FileSystem`.
	pub family:String,

	/// Outcome of the check.
	pub verdict:Verdict,
}

impl Check {

	/// Build a check with an explicit verdict.
	pub fn new(
		name:impl Into<String>,

		surface:impl Into<String>,

		family:impl Into<String>,

		verdict:Verdict,
	) -> Self {
		Self {
			name:name.into(),

			surface:surface.into(),

			family:family.into(),

			verdict,
		}
	}

	/// Build a passing check.
	pub fn Passed(
		name:impl Into<String>,

		surface:impl Into<String>,

		family:impl Into<String>,
	) -> Self {
		Self::new(name, surface, family, Verdict::Passed)
	}

	/// Build a failing check with expected/actual detail.
	pub fn Failed(
		name:impl Into<String>,

		surface:impl Into<String>,

		family:impl Into<String>,

		detail:impl Into<String>,
	) -> Self {
		Self::new(name, surface, family, Verdict::Failed(detail.into()))
	}

	/// Build a check whose oracle is not available yet.
	pub fn Unsupported(
		name:impl Into<String>,

		surface:impl Into<String>,

		family:impl Into<String>,

		detail:impl Into<String>,
	) -> Self {
		Self::new(name, surface, family, Verdict::Unsupported(detail.into()))
	}

	/// Build a check for a surface with no implementation or route.
	pub fn Gap(
		name:impl Into<String>,

		surface:impl Into<String>,

		family:impl Into<String>,

		detail:impl Into<String>,
	) -> Self {
		Self::new(name, surface, family, Verdict::Gap(detail.into()))
	}

	/// Whether the check passed.
	pub fn is_passed(&self) -> bool { self.verdict.is_passed() }

	/// Whether the check failed against its oracle.
	pub fn is_failed(&self) -> bool { self.verdict.is_failed() }

	/// Whether no oracle is available for the check.
	pub fn is_unsupported(&self) -> bool { self.verdict.is_unsupported() }

	/// Whether no implementation or route exists for the check.
	pub fn is_gap(&self) -> bool { self.verdict.is_gap() }

	/// Detail attached to a non-passing verdict, if any.
	pub fn detail(&self) -> Option<&str> { self.verdict.detail() }
}
