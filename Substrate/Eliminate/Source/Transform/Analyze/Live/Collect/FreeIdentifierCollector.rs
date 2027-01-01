//! # Eliminate::Transform::Analyze::Live::Collect::FreeIdentifierCollector: the visitor that collects the bare identifiers

/// The visitor that collects the bare identifiers an expression reads.
pub(in crate::Transform::Analyze::Live) struct CollectFreeIdentifierCollector {

	pub(in crate::Transform::Analyze::Live) Identifiers:Vec<String>,
}

mod Visit;
