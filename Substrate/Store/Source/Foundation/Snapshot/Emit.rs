//! # LibraryStore::Foundation::Snapshot::Emit: every table the build-script emitters read together, loaded once

/// Every table the build-script emitters read together, loaded once.
pub struct SnapshotEmit {
	pub Rails: Vec<crate::Flow::Rail::Type>,

	pub Subscriptions: Vec<crate::Projection::Subscription::Type>,

	pub Active: crate::Contract::Selection::Type,

	pub Capabilities: Vec<crate::Contract::Capability::Type>,

	pub Compositions: Vec<crate::Contract::Composition::Type>,

	pub Routes: Vec<crate::Contract::Route::Type>,
}

use super::*;
