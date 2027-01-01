//! # Reactor::Routing::Decision: chosen route or structured semantic gap

use super::{Fidelity, Route};

/// Result of resolving one surface against availability and policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
	/// Selected route, or `None` when this is a gap.
	pub route: Option<Route>,

	/// Selected implementation id, or `None` for a gap or implementation-free
	/// discard.
	pub implementation: Option<&'static str>,

	/// Declared fidelity of the selection; `Incompatible` for a gap.
	pub fidelity: Fidelity,

	/// Static explanation for reports and diagnostics.
	pub reason: &'static str,
}

impl Decision {
	/// Build a selected decision.
	pub const fn Chosen(
		route: Route,

		implementation: &'static str,

		fidelity: Fidelity,

		reason: &'static str,
	) -> Self {
		Self {
			route: Some(route),

			implementation: Some(implementation),

			fidelity,

			reason,
		}
	}

	/// Build a structured gap.
	pub const fn Gap(reason: &'static str) -> Self {
		Self {
			route: None,

			implementation: None,

			fidelity: Fidelity::Incompatible,

			reason,
		}
	}

	/// Whether no route could satisfy the surface.
	pub const fn is_gap(&self) -> bool { self.route.is_none() }

	/// Whether the selection counts as feature parity.
	pub const fn is_parity(&self) -> bool {
		!self.is_gap() && self.fidelity.counts_as_parity()
	}
}
