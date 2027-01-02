//! # Hosted::Test::Certificate::ResolverRowStateAndSessionMatchFreshness: resolver, row state and session freshness parity
//!
//! ## Contract
//!
//! - `Hosted::Certificate::Fresh::With` closure, `Fresh::With_Resolver` over
//!   `Resolver::Fn_Resolver`, and `Fresh::With_Session` over a `Session::Struct`
//!   MUST return identical problem lists for the same certificate, including a
//!   custom resolver-owned row and a changed/restored file.
//! - `Fresh::Fn` MUST equal `With_Resolver` with `Resolver::Current_Only`.
//! - A repeated freshness check in one session MUST stay memoized and equal to a
//!   fresh session.
//!
//! ## Limits
//!
//! - Temporary directory only; removed at the end.

#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("resolver-session");

	std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

	std::fs::write(Root.join("One.txt"), "one\n").expect("write one");

	std::fs::write(Root.join("Tree/Two.txt"), "two\n").expect("write two");

	let Rows = vec![
		DigestRow::From_File(&Root, "One.txt").expect("file row"),

		DigestRow::From_Directory(&Root, "Tree").expect("directory row"),

		DigestRow {
			Path: String::from("Custom"),

			Kind: String::from("File"),

			SHA256: String::from("aa"),

			Bytes: 1,

			Policy: String::new(),
		},
	];

	let Certificate = Cert(Rows, Vec::new());

	let Resolve = |Row: &DigestRow, _: &Path| -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"Custom" => Some(Ok((String::from("bb"), 2))),

			_ => None,
		}
	};

	let Closure = Hosted::Certificate::Fresh::With(&Certificate, &Root, &Resolve);

	let Adapter = Hosted::Certificate::Resolver::Fn_Resolver(&Resolve);

	let By_Resolver = Hosted::Certificate::Fresh::With_Resolver(
		&Certificate,
		&Root,
		&Adapter,
	);

	assert_eq!(Closure, By_Resolver);

	let Session = Hosted::Certificate::Session::Struct::New(&Root, Test_Resolver);

	let Sessioned = Hosted::Certificate::Fresh::With_Session(
		&Certificate,
		&Root,
		&Session,
	);

	assert_eq!(Sessioned, Closure);

	assert_eq!(
		Hosted::Certificate::Fresh::With_Session(&Certificate, &Root, &Session),
		Sessioned
	);

	assert_eq!(
		Hosted::Certificate::Fresh::Fn(&Certificate, &Root),
		Hosted::Certificate::Fresh::With_Resolver(
			&Certificate,
			&Root,
			&Hosted::Certificate::Resolver::Current_Only,
		)
	);

	// A changed file changes both the closure and session findings identically.
	std::fs::write(Root.join("One.txt"), "changed\n").expect("change one");

	let Changed_Closure = Hosted::Certificate::Fresh::With(&Certificate, &Root, &Resolve);

	let Fresh_Session =
		Hosted::Certificate::Session::Struct::New(&Root, Test_Resolver);

	assert_eq!(
		Hosted::Certificate::Fresh::With_Session(&Certificate, &Root, &Fresh_Session),
		Changed_Closure
	);

	assert!(Changed_Closure.iter().any(|Each| Each.Code == "StaleInput"));

	Clean(&Root);
}

struct Test_Resolver;

impl Hosted::Certificate::Resolver::Resolver for Test_Resolver {
	fn Resolve(
		&self,

		Row: &DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"Custom" => Some(Ok((String::from("bb"), 2))),

			_ => None,
		}
	}
}

fn Cert(Inputs: Vec<DigestRow>, Outputs: Vec<DigestRow>) -> Certificate {
	let Input = Key::Of(&[b"hosted-certificate-owner-test"]);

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
	Certificate::DigestRow,
	Derivation::{Certificate, Fold_Key, Key, MachineVersion},
};
