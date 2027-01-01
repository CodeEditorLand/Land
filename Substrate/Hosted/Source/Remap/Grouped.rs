//! # Hosted::Remap::Grouped: one destination with its sorted source items
//!
//! ## Contract
//!
//! - `Destination` is unique within a sorted group list.
//! - `Items` holds `(source, value)` pairs sorted by source key.
//!
//! ## Limits
//!
//! - The group does not fold values; `FoldGrouped` owns that.

/// One destination group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grouped<SourceKey, DestinationKey, V> {
	/// The destination key.
	pub Destination: DestinationKey,

	/// The `(source, value)` pairs sorted by source key.
	pub Items: Vec<(SourceKey, V)>,
}

impl<SourceKey, DestinationKey, V> Grouped<SourceKey, DestinationKey, V> {
	/// Builds one group.
	pub fn New(
		Destination: DestinationKey,

		Items: Vec<(SourceKey, V)>,
	) -> Self {
		Self { Destination, Items }
	}
}
