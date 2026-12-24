//! # LibraryStore::Test::Join::Command_Routes_Join_Routes_To_Their_Command_Source: Command Routes Join Routes To Their Command Source
//!
//! ## Contract
//!
//! - `Fn` pins the `Command_Routes_Join_Routes_To_Their_Command_Source` case as authored.

use std::path::Path;
use LibraryStore::Contract::Command;
use LibraryStore::Contract::Proxy;
use LibraryStore::Contract::Route;
use LibraryStore::Contract::Schema;
use LibraryStore::Contract::Service;

#[test]
fn Fn() {
	let Routes = Route::Defaults();

	let Command = Command::Type {
		Derivation:String::from("oxc:command"),

		ID:String::from("workbench.action.files.openFile"),

		Line:Some(40),

		Module:String::from(
			"src/vs/workbench/browser/actions/workspaceActions.ts",
		),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Inventory::Join::Command_Routes::Fn(&Routes, &[Command]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].ID, "Route/route/workbench.action.files.openFile");

	assert_eq!(Rows[0].Signature, "OpenFile");

	assert_eq!(Rows[0].Owner, "Mountain");

	assert_eq!(
		Rows[0].Source,
		"src/vs/workbench/browser/actions/workspaceActions.ts:40"
	);
}
