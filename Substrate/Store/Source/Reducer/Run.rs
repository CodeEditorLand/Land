//! # LibraryStore::Reducer::Run: dispatch one reducer by id
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: pushes `ID` on the running
//!   stack, runs `Inner` inside one transaction and pops the id.
//! - `Inner` MUST route each declared Store reducer id to its leaf `Fn(Store)`
//!   arm, then to a registered Element handler (`External_For`), and MUST
//!   refuse a registered-but-unimplemented reducer and an unknown id by name.
//! - `MUST` run every reducer arm in one transaction: a failure (including a
//!   hook's) rolls the whole reducer back.
//!
//! ## Limits
//!
//! - Each reducer arm lives in its own leaf module; this file only dispatches.
//! - The dispatcher check (`Check::Run::Every_Reducer_Has_A_Dispatcher`) scans
//!   this file for the `"ID" =>` arms.

use std::path::Path;

pub mod Tree_Derive;

pub mod Capability_Derive;

pub mod Subscription_Derive;

pub mod Position_Derive;

pub mod Selection_Derive;

pub mod Rail_Reduce;

pub mod Manifest_Derive_From_Rails;

pub mod Check_Run;

pub mod Key_Collect;

pub mod Feature_Derive;

pub mod Cascade_Run;

pub mod Freeze_Derive;

pub mod Concept_Fold;

pub mod Concept_Seal;

pub mod Connection_Derive;

pub mod View_Derive;

pub mod Column_Derive;

pub mod Index_Derive;

pub mod Listener_Derive;

pub mod Lock_Write;

pub mod Lock_Verify;

pub mod S2_Reflow;

pub mod Freeze_Run;

/// Dispatch one reducer by id, tracking the running stack.
pub fn Fn(Store:&Path, ID:&str) -> Result<String, String> {

	super::Running.with(|Cell| Cell.borrow_mut().push(ID.to_string()));

	let Outcome = Inner(Store, ID);

	super::Running.with(|Cell| {
		Cell.borrow_mut().pop();
	});

	Outcome
}

/// Run one reducer id inside the shared transaction.
fn Inner(Store:&Path, ID:&str) -> Result<String, String> {

	// A reducer is one transaction: every `Write_Rows` inside joins it and a
	// failure (including a hook's) rolls the whole reducer back.
	crate::Family::Txn(Store, || {
		match ID {
			"Tree::Derive" => Tree_Derive::Fn(Store),

			"Capability::Derive" => Capability_Derive::Fn(Store),

			"Subscription::Derive" => Subscription_Derive::Fn(Store),

			"Position::Derive" => Position_Derive::Fn(Store),

			"Selection::Derive" => Selection_Derive::Fn(Store),

			"Rail::Reduce" => Rail_Reduce::Fn(Store),

			"Manifest::Derive_From_Rails" => {
				Manifest_Derive_From_Rails::Fn(Store)
			},

			"Check::Run" => Check_Run::Fn(Store),

			"Key::Collect" => Key_Collect::Fn(Store),

			"Feature::Derive" => Feature_Derive::Fn(Store),

			"Cascade::Run" => Cascade_Run::Fn(Store),

			"Freeze::Derive" => Freeze_Derive::Fn(Store),

			"Concept::Fold" => Concept_Fold::Fn(Store),

			"Concept::Seal" => Concept_Seal::Fn(Store),

			"Connection::Derive" => Connection_Derive::Fn(Store),

			"View::Derive" => View_Derive::Fn(Store),

			"Column::Derive" => Column_Derive::Fn(Store),

			"Index::Derive" => Index_Derive::Fn(Store),

			"Listener::Derive" => Listener_Derive::Fn(Store),

			"Lock::Write" => Lock_Write::Fn(Store),

			"Lock::Verify" => Lock_Verify::Fn(Store),

			"S2::Reflow" => S2_Reflow::Fn(Store),

			"Freeze::Run" => Freeze_Run::Fn(Store),

			Other => {
				if let Some(Handler) = super::External_For(Other) {
					return Handler(Store);
				}

				let Rows = S!(super::Read(Store) |> Default);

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
