//! # Eliminate::Transform::Analyze::Live::Before::BeforeIdentifiers: the visitor that collects identifiers before the read

/// The visitor that collects identifiers of expressions ending before the
/// read.
pub(in crate::Transform::Analyze::Live) struct BeforeBeforeIdentifiers {
	/// Line and column the read begins at.
	pub(in crate::Transform::Analyze::Live) Read: (usize, usize),

	/// Every name read before `Read`.
	pub(in crate::Transform::Analyze::Live) Names: Vec<String>,
}

mod Visit;
