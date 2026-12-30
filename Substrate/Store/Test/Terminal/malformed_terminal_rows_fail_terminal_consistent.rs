//! # LibraryStore::Test::Terminal::malformed_terminal_rows_fail_terminal_consistent: malformed Terminal rows fail Terminal_Consistent
//!
//! ## Contract
//!
//! - `Fn` pins the `malformed_terminal_rows_fail_terminal_consistent` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("terminal-malformed");

	let Store = Fixture.Dir("Target").join("Knowledge.redb");

	let Valid = Row(
		"Valid",

		"Mountain",

		"ExitCode",

		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs:1",

		"0",

		&["Step"],
	);

	assert!(
		Terminal::Validate(&Store, &Valid).is_ok(),

		"a complete row is accepted"
	);

	let Bad_Rows: Vec<(&str, Terminal::Type)> = vec![
		(
			"empty id",

			Terminal::Type {
				ID: String::new(),
				..Valid.clone()
			},
		),

		(
			"empty owner",

			Terminal::Type {
				Owner: String::new(),
				..Valid.clone()
			},
		),

		(
			"empty kind",

			Terminal::Type {
				Kind: String::new(),
				..Valid.clone()
			},
		),

		(
			"empty trigger",

			Terminal::Type {
				Trigger: String::new(),
				..Valid.clone()
			},
		),

		(
			"empty gate",

			Terminal::Type {
				Gate: String::new(),
				..Valid.clone()
			},
		),

		(
			"empty cleanup step",

			Terminal::Type {
				Cleanup: vec![String::new()],
				..Valid.clone()
			},
		),
	];

	for (Name, Bad) in &Bad_Rows {
		assert!(
			Terminal::Validate(&Store, Bad).is_err(),

			"Validate refuses {Name}"
		);

		assert!(
			Terminal::Write(&Store, std::slice::from_ref(Bad)).is_err(),

			"Write refuses {Name}"
		);
	}

	// Store a valid row, then write a malformed row by hand: the family
	// consistency pass must report it under Terminal_Consistent.
	Terminal::Write(&Store, &[Valid.clone()]).expect("writes the valid terminal");

	{
		let Database = redb::Database::open(&Store).expect("opens the store");

		let Write = Database.begin_write().expect("begins a write");

		{
			let mut Table = Write
				.open_table(
					Tabular::Storage::Table::Structure::Fault::Terminal::Const,
				)
				.expect("opens the Terminal table");

			let Malformed = Terminal::Type {
				ID: String::from("Malformed"),

				Owner: String::new(),

				..Valid.clone()
			};

			let Bytes =
				serde_json::to_vec(&Malformed).expect("encodes the malformed row");

			Table
				.insert("Malformed", Bytes.as_slice())
				.expect("inserts the malformed row");
		}

		Write.commit().expect("commits the malformed row");
	}

	let Bad = Terminal::Consistent(&Store).expect("reads terminals");

	assert_eq!(
		Bad.len(),

		1,

		"one malformed row fails Terminal::Consistent: {Bad:?}"
	);

	assert_eq!(Bad[0].0, "Malformed");

	assert!(
		Bad[0]
			.1
			.contains("a terminal needs an id, owner, kind, trigger and gate"),

		"the refusal names the missing field class: {}",

		Bad[0].1
	);

	let Diagnostics = Family_Consistent::Fn(&Store).expect("runs family consistency");

	let Reported: Vec<&LibraryStore::Build::Check::Diagnostic::Struct> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Terminal_Consistent")
		.collect();

	assert_eq!(
		Reported.len(),

		1,

		"Terminal_Consistent reports the malformed row: {Reported:?}"
	);

	assert_eq!(Reported[0].Subject, "Malformed");

	assert_eq!(Reported[0].Severity, "Error");

	assert!(
		Reported[0]
			.Message
			.contains("a terminal needs an id, owner, kind, trigger and gate"),

		"the diagnostic carries the refusal: {}",

		Reported[0].Message
	);
}

use LibraryStore::Build::Check::Run::Family::Family_Consistent;

use LibraryStore::Lifecycle::Terminal;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::{
	Lifecycle::Terminal::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
