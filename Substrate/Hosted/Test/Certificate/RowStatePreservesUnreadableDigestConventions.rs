//! # Hosted::Test::Certificate::RowStatePreservesUnreadableDigestConventions: row state, unreadable digest conventions and section folds
//!
//! ## Contract
//!
//! - `Row_State::Same_Row` MUST keep the SHA authority and zero-byte glob
//!   compatibility: a recorded `0` byte count matches any current count, a
//!   non-zero recorded count must match.
//! - `Row_State::State_Row` MUST produce the canonical `<Kind>\u{1f}<State>` row
//!   with `Error_Digest::Bytes` hashing the error text through `Digest::Bytes`
//!   and `Error_Digest::Certificate_Error` folding
//!   `Digest::Parts(["land.provenance-certificate-error/1", Why])`, for
//!   `Current`/`Missing`/`Empty`/`Unreadable`/`Recorded` states.
//! - `Current_Section_Root::Fn` MUST fold state rows with `Error_Digest::Bytes`
//!   through `Digest::Certificate_Rows`; `Session::Section_Rows` MUST build the
//!   same rows with `Error_Digest::Certificate_Error` for the Maintain Merkle
//!   fold.
//! - `Row_State::Resolve_Current` MUST classify a resolver error as
//!   `Unreadable`, a missing file as `Missing`, a non-directory as `Missing`, and
//!   an empty glob digest as `Glob_Empty`.
//!
//! ## Limits
//!
//! - Temporary directory only; removed at the end.

#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("row-state");

	std::fs::write(Root.join("a.txt"), "alpha").expect("write a");

	let Zero = DigestRow {
		Path: String::from("a.txt"),

		Kind: String::from("Glob"),

		SHA256: String::from("cc"),

		Bytes: 0,

		Policy: String::new(),
	};

	assert!(Row_State::Same_Row(&Zero, "cc", 7));

	assert!(!Row_State::Same_Row(&Zero, "dd", 7));

	let Counted = DigestRow { Path: String::from("a.txt"), Kind: String::from("File"), SHA256: String::from("cc"), Bytes: 5, Policy: String::new() };

	assert!(Row_State::Same_Row(&Counted, "cc", 5));

	assert!(!Row_State::Same_Row(&Counted, "cc", 6));

	let Row = DigestRow { Path: String::from("a.txt"), Kind: String::from("File"), SHA256: String::from("aa"), Bytes: 1, Policy: String::from("CheckedIn") };

	let Unreadable = Row_State::Current_Row::Unreadable(String::from("boom"));

	let Bytes_Row = Row_State::State_Row(&Row, &Unreadable, Row_State::Error_Digest::Bytes);

	assert_eq!(Bytes_Row.Kind, "File\u{1f}Unreadable");

	assert_eq!(Bytes_Row.SHA256, Hosted::Digest::Bytes::Fn(b"boom"));

	assert_eq!(Bytes_Row.Bytes, 0);

	assert_eq!(Bytes_Row.Policy, "CheckedIn");

	let Cert_Row = Row_State::State_Row(&Row, &Unreadable, Row_State::Error_Digest::Certificate_Error);

	assert_eq!(Cert_Row.Kind, "File\u{1f}Unreadable");

	assert_eq!(
		Cert_Row.SHA256,
		Hosted::Digest::Parts::Fn(&[
			"land.provenance-certificate-error/1",
			"boom",
		])
	);

	assert_ne!(Bytes_Row.SHA256, Cert_Row.SHA256);

	let Missing = Row_State::State_Row(&Row, &Row_State::Current_Row::Missing { Label: "file" }, Row_State::Error_Digest::Bytes);

	assert_eq!(Missing.Kind, "File\u{1f}Missing");

	assert_eq!(Missing.SHA256, "");

	let Empty = Row_State::State_Row(&Row, &Row_State::Current_Row::Glob_Empty, Row_State::Error_Digest::Bytes);

	assert_eq!(Empty.Kind, "File\u{1f}Empty");

	let Recorded = Row_State::State_Row(&Row, &Row_State::Current_Row::Skipped, Row_State::Error_Digest::Bytes);

	assert_eq!(Recorded.Kind, "File\u{1f}Recorded");

	assert_eq!(Recorded.SHA256, "aa");

	assert_eq!(Recorded.Bytes, 1);

	let Resolve = |Row: &DigestRow, _: &Path| -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"a.txt" => Some(Err(String::from("boom"))),

			_ => None,
		}
	};

	let Adapter = Hosted::Certificate::Resolver::Fn_Resolver(&Resolve);

	let Missing_File = DigestRow::From_Text("absent.txt", "x");

	assert!(matches!(
		Row_State::Resolve_Current(&Missing_File, &Root, &Adapter),
		Row_State::Current_Row::Missing { .. }
	));

	let Rows = vec![Row.clone()];

	let Root_ = Hosted::Certificate::Current_Section_Root::Fn(&Root, &Rows, &Resolve);

	assert_eq!(
		Root_,
		Hosted::Digest::Certificate_Rows::Fn(&vec![Bytes_Row.clone()])
	);

	let Session = Hosted::Certificate::Session::Struct::New(&Root, Scripted_Resolver);

	let Session_Rows = Session.Section_Rows(
		&Cert(Vec::new(), Vec::new()),
		&Rows,
		Row_State::Error_Digest::Certificate_Error,
	);

	assert_eq!(Session_Rows.len(), 1);

	assert_eq!(Session_Rows[0].Kind, "File\u{1f}Unreadable");

	assert_eq!(
		Session_Rows[0].SHA256,
		Hosted::Digest::Parts::Fn(&[
			"land.provenance-certificate-error/1",
			"boom",
		])
	);

	Clean(&Root);
}

struct Scripted_Resolver;

impl Hosted::Certificate::Resolver::Resolver for Scripted_Resolver {
	fn Resolve(
		&self,

		Row: &DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"a.txt" => Some(Err(String::from("boom"))),

			_ => None,
		}
	}
}

fn Cert(Inputs: Vec<DigestRow>, Outputs: Vec<DigestRow>) -> Certificate {
	let Input = Key::Of(&[b"hosted-certificate-row-state-test"]);

	let Final_Key = Fold_Key(&Input, &[]);

	Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: MachineVersion.to_string(),

		Domain: String::from("Test.Certificate"),

		Generator: String::from("Hosted Test Generator"),

		Version: String::from("1"),

		Input: Input.clone(),

		Key: Final_Key,

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs,

		Outputs,

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: BBTreeMap::new(),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Hosted::{
	Certificate::{DigestRow, Row_State},
	Derivation::{Certificate, Fold_Key, Key, MachineVersion},
};
