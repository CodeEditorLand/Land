//! # Tabular::Test::Descriptor: one record family's declaration
//!
//! ## Contract
//!
//! - `Descriptor` MUST carry the family's name, schema, table, subject, reads,
//!   message, title, projection, visibility, event flag, fields, check, count,
//!   ids, key mode, rows, eval and consistent callbacks.
//! - `Key_Mode` MUST expose `Full`, `Summary` and `None` as distinct values.
//! - Each callback MUST be callable with a `&Path` and return the declared
//!   result type.
//!
//! ## Limits
//!
//! - Uses one synthetic descriptor and a scratch path that is never read; the
//!   family macro and generic engine stay in `Store::Family`.
//! - Does not test serialization or any ordering of the rows callback.
//!
//! Because: `Descriptor` is the data contract shared between Tabular and
//! Store's family engine, so its field names and callback shapes are pinned.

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

use redb::TableHandle;
use Tabular::Descriptor::{Descriptor, Key_Mode};

fn Count(_:&Path) -> Result<usize, String> { Ok(1) }

fn Ids(_:&Path) -> Result<Vec<String>, String> { Ok(vec![String::from("Error/E1")]) }

fn Rows(_:&Path) -> Result<Vec<serde_json::Value>, String> {
	Ok(vec![serde_json::json!({ "Id": "Error/E1", "Code": "E1" })])
}

fn Eval(_:&Path, Key:&str) -> Result<Option<String>, String> {
	Ok(Some(format!("Error {Key} code=E1")))
}

fn Consistent(_:&Path) -> Result<Vec<(String, String)>, String> {
	Ok(vec![(String::from("Error/E1"), String::from("bad code"))])
}

fn Fixture() -> Descriptor {
	Descriptor {
		Name:"Error",
		Schema:"Land.Knowledge.Error/dev",
		Table:Tabular::Table::Error,
		Subject:"Substrate/Store::Error",
		Reads:&["Error"],
		Message:"every error names its boundary and code",
		Title:"Errors",
		Projection:Some("errors"),
		Visibility:"Public",
		Event:false,
		Field:&["Id", "Code"],
		Check:"Error_Consistent",
		Count:Count,
		Ids:Ids,
		Key_Mode:Key_Mode::Summary,
		Rows:Rows,
		Eval:Eval,
		Consistent:Consistent,
	}
}

#[test]
fn Descriptor_Carries_Every_Declared_Field_And_Callback() {
	let D = Fixture();

	let At = Path::new("unused.redb");

	assert_eq!(D.Name, "Error");

	assert_eq!(D.Schema, "Land.Knowledge.Error/dev");

	assert_eq!(D.Table.name(), "Error");

	assert_eq!(D.Subject, "Substrate/Store::Error");

	assert_eq!(D.Reads, &["Error"]);

	assert_eq!(D.Message, "every error names its boundary and code");

	assert_eq!(D.Title, "Errors");

	assert_eq!(D.Projection, Some("errors"));

	assert_eq!(D.Visibility, "Public");

	assert!(!D.Event);

	assert_eq!(D.Field, &["Id", "Code"]);

	assert_eq!(D.Check, "Error_Consistent");

	assert_eq!((D.Count)(At).unwrap(), 1);

	assert_eq!((D.Ids)(At).unwrap(), vec![String::from("Error/E1")]);

	assert_eq!((D.Rows)(At).unwrap().len(), 1);

	assert_eq!(
		(D.Eval)(At, "Error/E1").unwrap(),
		Some(String::from("Error Error/E1 code=E1"))
	);

	assert_eq!(
		(D.Consistent)(At).unwrap(),
		vec![(String::from("Error/E1"), String::from("bad code"))]
	);

	assert_eq!(D.Key_Mode, Key_Mode::Summary);
}

#[test]
fn Key_Mode_Exposes_Three_Distinct_Copyable_Variants() {
	let Full_Mode = Key_Mode::Full;

	let Summary_Mode = Key_Mode::Summary;

	let No_Keys = Key_Mode::None;

	assert_ne!(Full_Mode, Summary_Mode);

	assert_ne!(Summary_Mode, No_Keys);

	assert_ne!(Full_Mode, No_Keys);

	let Copied = Full_Mode;

	assert_eq!(Full_Mode, Copied);

	assert!(format!("{Full_Mode:?}").contains("Full"));

	assert!(format!("{Summary_Mode:?}").contains("Summary"));

	assert!(format!("{No_Keys:?}").contains("None"));
}
