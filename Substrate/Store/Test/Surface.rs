//! # LibraryStore::Test::Surface: Surface and Mechanism row validation and the store census
//!
//! ## Contract
//!
//! - `Surface::Validate` MUST accept a complete surface whose `ID` equals
//!   `Surface::Id_Of(<Plane>, <Mechanism>, <Key>, <Method>)` and MUST refuse a
//!   non-canonical id, a missing field, an unknown plane or mechanism, an
//!   unknown provider or an unknown status (mechanism: `Result`).
//! - A `Derived` or `Hole` surface MAY carry provider `Unknown`, while a
//!   `Declared` surface MUST name a provider.
//! - `Mechanism::Defaults()` MUST declare valid mechanisms whose plane is in
//!   `Mechanism::Planes` and whose collector is non-empty.
//! - `Surface::Write`/`Read` MUST round-trip rows, and `Surface::Census(<At>)`
//!   MUST count total/derived/hole surfaces per mechanism.
//!
//! ## Limits
//!
//! - Only the `RendererMain` fixture, the mechanism defaults and two written
//!   surfaces are exercised.
//! - Census assertions cover two mechanisms, not the full mechanism universe.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use LibraryStore::{Mechanism, Surface};

mod Support;

use Support::Scratch;

fn Row() -> Surface::Type {
	Surface::Type {
		Derivation:String::from("test"),

		ID:Surface::Id_Of(
			"RendererMain",
			"channel-registration",
			"statusbar",
			"",
		),

		Key:String::from("statusbar"),

		Mechanism:String::from("channel-registration"),

		Method:String::new(),

		Owner:String::from("Wind"),

		Plane:String::from("RendererMain"),

		Provider:String::from("Native"),

		Signature:String::new(),

		Source:String::from("vs/workbench/browser/statusbar.ts:12"),

		Status:String::from("Derived"),
	}
}

#[test]
fn A_Complete_Surface_Is_Accepted() {
	assert!(Surface::Validate(Path::new(""), &Row()).is_ok());
}

#[test]
fn The_Id_Must_Be_Canonical() {
	let mut Each = Row();

	Each.ID = String::from("RendererMain/channel-registration/other");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Method = String::from("set");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	Each.ID = Surface::Id_Of(
		"RendererMain",
		"channel-registration",
		"statusbar",
		"set",
	);

	assert!(Surface::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Missing_Fields_Are_Refused() {
	for Clear in [0usize, 1, 2, 3, 4] {
		let mut Each = Row();

		match Clear {
			0 => Each.ID.clear(),

			1 => Each.Plane.clear(),

			2 => Each.Mechanism.clear(),

			3 => Each.Key.clear(),

			_ => Each.Source.clear(),
		}

		assert!(Surface::Validate(Path::new(""), &Each).is_err());
	}
}

#[test]
fn Unknown_Plane_And_Mechanism_Are_Refused() {
	let mut Each = Row();

	Each.Plane = String::from("Nowhere");

	Each.ID =
		Surface::Id_Of("Nowhere", "channel-registration", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Mechanism = String::from("telepathy");

	Each.ID = Surface::Id_Of("RendererMain", "telepathy", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Provider_And_Status_Are_Checked() {
	let mut Each = Row();

	Each.Provider = String::from("Magic");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Provider = String::from("Unknown");

	Each.Status = String::from("Derived");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_ok(),
		"a Derived surface may not know its provider yet"
	);

	Each.Status = String::from("Declared");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_err(),
		"a Declared surface must name a provider"
	);

	let mut Each = Row();

	Each.Status = String::from("Hole");

	Each.Provider = String::from("Unknown");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_ok(),
		"a Hole may have no provider yet"
	);

	let mut Each = Row();

	Each.Status = String::from("Maybe");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn The_Mechanism_Defaults_Name_Their_Plane_And_Collector() {
	let Rows = Mechanism::Defaults();

	assert!(!Rows.is_empty(), "the mechanism universe is declared");

	for Each in &Rows {
		assert!(
			Mechanism::Validate(Path::new(""), Each).is_ok(),
			"mechanism `{}` validates",
			Each.ID
		);

		assert!(
			Mechanism::Planes.contains(&Each.Plane.as_str()),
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

#[test]
fn Surfaces_Write_Read_And_Census_By_Mechanism() {
	let At = Scratch("surface");

	Mechanism::Write(&At, &Mechanism::Defaults()).expect("writes mechanisms");

	let mut Hole = Row();

	Hole.ID = Surface::Id_Of("RendererMain", "getChannel", "unresolved", "");

	Hole.Mechanism = String::from("getChannel");

	Hole.Key = String::from("unresolved");

	Hole.Provider = String::from("Unknown");

	Hole.Status = String::from("Hole");

	Hole.Source = String::from("getChannel(Name) at module.ts:40");

	let Rows = vec![Row(), Hole];

	Surface::Write(&At, &Rows).expect("writes surfaces");

	let Back = Surface::Read(&At).expect("reads surfaces");

	assert_eq!(Back.len(), 2, "both surfaces round-trip");

	let Census = Surface::Census(&At).expect("census");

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
