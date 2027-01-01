//! # LibraryStore::Flow::Reducer::Run::Inner: run one reducer id inside the shared transaction
//!
//! ## Limits
//!
//! - One arm per Store reducer; each arm is a leaf module.

/// Run one reducer id inside the shared transaction.
pub(super) fn Fn(Store: &Path, ID: &str) -> Result<String, String> {
	// A reducer is one transaction: every `Write_Rows` inside joins it and a
	// failure (including a hook's) rolls the whole reducer back.
	crate::Foundation::Family::Txn::Fn(Store, || {
		match ID {
			"Tree::Derive" => super::Derive::Tree_Derive::Fn(Store),

			"Capability::Derive" => super::Derive::Capability_Derive::Fn(Store),

			"Subscription::Derive" => {
				super::Derive::Subscription_Derive::Fn(Store)
			},

			"Position::Derive" => super::Derive::Position_Derive::Fn(Store),

			"Selection::Derive" => super::Derive::Selection_Derive::Fn(Store),

			"Rail::Reduce" => super::Reduce::Rail_Reduce::Fn(Store),

			"Manifest::Derive_From_Rails" => {
				super::Reduce::Manifest_Derive_From_Rails::Fn(Store)
			},

			"Check::Run" => super::Reduce::Check_Run::Fn(Store),

			"Key::Collect" => super::Reduce::Key_Collect::Fn(Store),

			"Feature::Derive" => super::Derive::Feature_Derive::Fn(Store),

			"Cascade::Run" => super::Seal::Cascade_Run::Fn(Store),

			"Freeze::Derive" => super::Seal::Freeze_Derive::Fn(Store),

			"Concept::Fold" => super::Reduce::Concept_Fold::Fn(Store),

			"Concept::Seal" => super::Reduce::Concept_Seal::Fn(Store),

			"Connection::Derive" => super::Derive::Connection_Derive::Fn(Store),

			"View::Derive" => super::Derive::View_Derive::Fn(Store),

			"Column::Derive" => super::Derive::Column_Derive::Fn(Store),

			"Index::Derive" => super::Derive::Index_Derive::Fn(Store),

			"Listener::Derive" => super::Derive::Listener_Derive::Fn(Store),

			"Lock::Write" => super::Seal::Lock_Write::Fn(Store),

			"Lock::Verify" => super::Seal::Lock_Verify::Fn(Store),

			"S2::Reflow" => super::Reduce::S2_Reflow::Fn(Store),

			"Freeze::Run" => super::Seal::Freeze_Run::Fn(Store),

			Other => {
				if let Some(Handler) = super::super::External_For::Fn(Other) {
					return Handler(Store);
				}

				let Rows = S!(super::super::Read(Store) |> Default);

				match Rows.iter().find(|Each| Each.ID == Other) {
					Some(One) => {
						Err(format!(
							"reducer `{Other}` is registered ({}, {}) but no \
							 dispatcher implements it in this build",
							One.Element, One.Kind
						))
					},

					None => {
						Err(format!(
							"unknown reducer `{Other}` (try `reducers`)"
						))
					},
				}
			},
		}
	})
}

use std::path::Path;
