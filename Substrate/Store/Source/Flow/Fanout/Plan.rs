//! # LibraryStore::Flow::Fanout::Plan: fan a write-set out to the views reading those tables and the hooks attached to their writes (`After`)

/// Fan a write-set out to the views reading those tables and the hooks
/// attached to their writes (`After`).
pub fn Fn(Store: &Path, Table: &[String]) -> Result<FlowFanout, String> {
	let mut Views: Vec<String> = Vec::new();

	let mut Hooks: Vec<String> = Vec::new();

	for One in Table {
		for Each in crate::Projection::View::Reading::Fn(Store, One)? {
			if !Views.contains(&Each.ID) {
				Views.push(Each.ID);
			}
		}

		for Each in crate::Flow::Hook::Attached::Fn(Store, One, "After")? {
			if !Hooks.contains(&Each.ID) {
				Hooks.push(Each.ID);
			}
		}
	}

	Views.sort();

	Hooks.sort();

	Ok(FlowFanout { Hooks, Table: Table.to_vec(), Views })
}

use super::*;
