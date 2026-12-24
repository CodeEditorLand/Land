//! # LibraryStore::Test::Surface::The_Mechanism_Defaults_Name_Their_Plane_And_Collector: The Mechanism Defaults Name Their Plane And Collector
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Mechanism_Defaults_Name_Their_Plane_And_Collector` case as authored.

#[test]
fn Fn() {
	let Rows = Mechanism::Defaults();

	assert!(!Rows.is_empty(), "the mechanism universe is declared");

	for Each in &Rows {
		assert!(
			Mechanism::Validate(Path::new(""), Each).is_ok(),
			"mechanism `{}` validates",
			Each.ID
		);

		assert!(
			Mechanism::Planes::Const.contains(&Each.Plane.as_str()),
			"mechanism `{}` names a declared plane",
			Each.ID
		);

		assert!(
			!Each.Collector.is_empty(),
			"mechanism `{}` names a collector or Pending",
			Each.ID
		);
	}

	for Needed in
		["getChannel", "channel-registration", "tauri-command", "contributes"]
	{
		assert!(
			Rows.iter().any(|Each| Each.ID == Needed),
			"the universe names `{Needed}`"
		);
	}
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
