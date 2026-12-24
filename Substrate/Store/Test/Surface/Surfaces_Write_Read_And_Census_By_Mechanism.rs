//! # LibraryStore::Test::Surface::Surfaces_Write_Read_And_Census_By_Mechanism: Surfaces Write Read And Census By Mechanism
//!
//! ## Contract
//!
//! - `Fn` pins the `Surfaces_Write_Read_And_Census_By_Mechanism` case as authored.

#[test]
fn Fn() {
	let At = Scratch("surface");

	Mechanism::Write(&At, &Mechanism::Defaults()).expect("writes mechanisms");

	let mut Hole = Row();

	Hole.ID = Surface::Id_Of::Fn("RendererMain", "getChannel", "unresolved", "");

	Hole.Mechanism = String::from("getChannel");

	Hole.Key = String::from("unresolved");

	Hole.Provider = String::from("Unknown");

	Hole.Status = String::from("Hole");

	Hole.Source = String::from("getChannel(Name) at module.ts:40");

	let Rows = vec![Row(), Hole];

	Surface::Write(&At, &Rows).expect("writes surfaces");

	let Back = Surface::Read(&At).expect("reads surfaces");

	assert_eq!(Back.len(), 2, "both surfaces round-trip");

	let Census = Surface::Census::Fn(&At).expect("census");

	let Register = Census
		.iter()
		.find(|Each| Each.Mechanism == "channel-registration")
		.expect("channel-registration is counted");

	assert_eq!(Register.Total, 1);

	assert_eq!(Register.Derived, 1);

	assert_eq!(Register.Hole, 0);

	let Get = Census
		.iter()
		.find(|Each| Each.Mechanism == "getChannel")
		.expect("getChannel is counted");

	assert_eq!(Get.Total, 1);

	assert_eq!(Get.Hole, 1);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;
