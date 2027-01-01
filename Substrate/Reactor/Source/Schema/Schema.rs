//! # Reactor::Schema::Schema: sorted, duplicate-free descriptor collection
//!
//! ## Contract
//!
//! - `new(descriptors)` MUST sort by `id` and keep the first descriptor per
//!   duplicate id (a stable sort followed by id-based deduplication).
//! - `find(id)` MUST binary-search the sorted descriptors and return `None`
//!   when absent.
//! - `by_plane`, `by_mechanism` and `by_namespace` MUST yield matching
//!   descriptors in sorted id order.
//! - `summary()` MUST return `SchemaSummary::Build(self)`.
//!
//! ## Limits
//!
//! - The schema is immutable after construction; later duplicate ids are
//!   discarded, not merged.

use super::{Descriptor, Mechanism, Plane, SchemaSummary};

/// Sorted, duplicate-free collection of schema descriptors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
	/// Descriptors sorted by `id`, unique by `id`.
	descriptors: Vec<Descriptor>,
}

impl Schema {
	/// Build a schema: sort by id, keeping the first descriptor per duplicate
	/// id.
	pub fn new(mut Descriptors: Vec<Descriptor>) -> Self {
		Descriptors.sort_by(|Left, Right| Left.id.cmp(&Right.id));

		// `dedup_by` passes the later element first, so the earlier (first)
		// descriptor with an id is the one kept.
		Descriptors.dedup_by(|Later, Earlier| Later.id == Earlier.id);

		Self { descriptors: Descriptors }
	}

	/// Number of descriptors.
	pub fn len(&self) -> usize { self.descriptors.len() }

	/// Whether the schema holds no descriptors.
	pub fn is_empty(&self) -> bool { self.descriptors.is_empty() }

	/// Descriptors in ascending id order.
	pub fn iter(&self) -> std::slice::Iter<'_, Descriptor> {
		self.descriptors.iter()
	}

	/// Look up one descriptor by exact id.
	pub fn find(&self, ID: &str) -> Option<&Descriptor> {
		self.descriptors
			.binary_search_by(|Descriptor| Descriptor.id.as_str().cmp(ID))
			.ok()
			.map(|Index| &self.descriptors[Index])
	}

	/// Descriptors of one plane in ascending id order.
	pub fn by_plane(
		&self,

		Plane: Plane,
	) -> impl Iterator<Item = &Descriptor> + '_ {
		self.descriptors
			.iter()
			.filter(move |Descriptor| Descriptor.plane == Plane)
	}

	/// Descriptors of one mechanism in ascending id order.
	pub fn by_mechanism(
		&self,

		Mechanism: Mechanism,
	) -> impl Iterator<Item = &Descriptor> + '_ {
		self.descriptors
			.iter()
			.filter(move |Descriptor| Descriptor.mechanism == Mechanism)
	}

	/// Descriptors of one namespace in ascending id order.
	pub fn by_namespace<'a>(
		&'a self,

		Namespace: &'a str,
	) -> impl Iterator<Item = &'a Descriptor> + 'a {
		self.descriptors
			.iter()
			.filter(move |Descriptor| Descriptor.namespace == Namespace)
	}

	/// Deterministic counts over this schema.
	pub fn summary(&self) -> SchemaSummary { SchemaSummary::Build(self) }
}
