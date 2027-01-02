//! # Hosted::Test::Certificate: canonical schema, full freshness and authority
//!
//! ## Contract
//!
//! - `Canonical_JSON_Is_Deterministic_And_Accepts_Legacy_Sha256`: canonical
//!   rendering sorts rows/dependencies, emits `SHA256` only, round-trips
//!   through `Parse`, and `Parse` accepts the legacy `Sha256` field spelling.
//! - `Verify_Reports_Tampered_Key_Unknown_Kind_And_Shape`: structural
//!   verification reports `KeyMismatch`, `InvalidKind` and `InvalidDigest`.
//! - `Fresh_Verifies_File_Directory_Glob_And_Section_Rows`: freshness
//!   recomputes every recorded digest kind, reports stale inputs, drifted or
//!   missing outputs, and catches new files appearing inside a directory or
//!   glob.
//! - `Batch_Verify_And_Fresh_Preserve_Order`: batch APIs verify multiple
//!   certificates and return one result per input in order.
//! - `Generator_Authority_Checks_Domain_And_Generator`: authority helpers
//!   reject a mismatched generator or domain.
//! - `ResolverRowStateAndSessionMatchFreshness`: closure, `Resolver` and
//!   `Session` freshness views return identical findings for the same
//!   certificate, including custom rows and changed/restored files.
//! - `RowStatePreservesUnreadableDigestConventions`: `Same_Row` zero-byte glob
//!   compatibility, `<Kind>\u{1f}<State>` state rows under both unreadable
//!   digest conventions, `Resolve_Current` classification and the section-root
//!   fold parity.
//! - `DeclaredRowsAndOutputStateMatchLedgerVocabulary`: declared input/output
//!   row classification over one vocabulary/source and declared output state
//!   checking (`Current`/`Missing`/`Changed`).
//! - `MUST` write only under a unique OS temp directory and remove it.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::{
	Certificate::{
		Authority,
		Canonical_JSON,
		Check_Generator,
		DigestRow,
		Fresh::Artifact_Batch as Verify_Artifact_Batch,
		Fresh::Batch as Fresh_Batch,
		Fresh::Fn as Fresh,
		Fresh::With as Fresh_With,
		Invariant,
		JSON,
		Parse,
		Verify,
		Verify_Authority,
	},
	Derivation::{Certificate, Fold_Key, Key, MachineVersion},
};

fn Scratch(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("hosted-certificate", Name)
}

fn Clean(Root: &Path) { TestSupport::Scratch::Clean::Fn(Root); }

fn Sample(Inputs: Vec<DigestRow>, Outputs: Vec<DigestRow>) -> Certificate {
	let Input = Key::Of(&[b"hosted-certificate-test"]);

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

		Invariants: vec![Invariant {
			ID: String::from("schema"),

			Ok: true,

			Detail: String::from("ok"),
		}],

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: BBTreeMap::new(),
	}
}

#[test]
fn Canonical_JSON_Is_Deterministic_And_Accepts_Legacy_Sha256() {
	let Row_A = DigestRow::From_Text("b.txt", "beta");

	let Row_B = DigestRow::From_Text("a.txt", "alpha");

	let First = Sample(
		vec![Row_A.clone(), Row_B.clone()],
		vec![DigestRow::From_Text("z.txt", "z").With_Policy("CheckedIn")],
	);

	let Second = Sample(
		vec![Row_B.clone(), Row_A.clone()],
		vec![DigestRow::From_Text("z.txt", "z").With_Policy("CheckedIn")],
	);

	let Canonical_A = Canonical_JSON(&First).expect("canonical json");

	let Canonical_B = Canonical_JSON(&Second).expect("canonical json");

	assert_eq!(Canonical_A, Canonical_B);

	assert!(Canonical_A.ends_with('\n'));

	assert!(Canonical_A.contains("\"SHA256\""));

	assert!(!Canonical_A.contains("\"Sha256\""));

	assert!(
		Canonical_A.find("\"a.txt\"").expect("a row")
			< Canonical_A.find("\"b.txt\"").expect("b row")
	);

	let Parsed = Parse(&Canonical_A).expect("parse canonical");

	assert_eq!(Parsed.Inputs[0].Path, "a.txt");

	assert_eq!(JSON(&Parsed).expect("json"), Canonical_A);

	let Legacy = Canonical_A.replace("\"SHA256\"", "\"Sha256\"");

	let From_Legacy = Parse(&Legacy).expect("parse legacy alias");

	assert_eq!(From_Legacy.Inputs[0].SHA256, Row_B.SHA256);

	let Emitted = JSON(&From_Legacy).expect("emit canonical spelling");

	assert!(Emitted.contains("\"SHA256\""));

	assert!(!Emitted.contains("\"Sha256\""));

	assert!(
		Verify(&From_Legacy).is_empty(),
		"legacy field spelling must stay verifiable: {:?}",
		Verify(&From_Legacy)
	);
}

#[test]
fn Verify_Reports_Tampered_Key_Unknown_Kind_And_Shape() {
	let Valid = Sample(
		vec![DigestRow::From_Text("a.txt", "alpha")],
		vec![DigestRow::From_Text("out.txt", "out").With_Policy("CheckedIn")],
	);

	assert!(Verify(&Valid).is_empty(), "{:?}", Verify(&Valid));

	let mut Tampered = Valid.clone();

	Tampered.Key = Key::Of(&[b"other"]);

	assert!(Verify(&Tampered).iter().any(|Each| Each.Code == "KeyMismatch"));

	let mut Unknown = Valid.clone();

	Unknown.Inputs[0].Kind = String::from("Archive");

	assert!(Verify(&Unknown).iter().any(|Each| Each.Code == "InvalidKind"));

	let mut Bad_Shape = Valid.clone();

	Bad_Shape.Inputs[0].SHA256 = String::from("not-a-digest");

	assert!(Verify(&Bad_Shape).iter().any(|Each| Each.Code == "InvalidDigest"));

	let mut Symbolic_With_Bytes = Valid.clone();

	Symbolic_With_Bytes.Inputs.push(DigestRow {
		Path: String::from("symbol"),
		Kind: String::from("Symbolic"),
		SHA256: String::new(),
		Bytes: 3,
		Policy: String::new(),
	});

	assert!(
		Verify(&Symbolic_With_Bytes)
			.iter()
			.any(|Each| Each.Code == "InvalidDigest")
	);
}

#[test]
fn Fresh_Verifies_File_Directory_Glob_And_Section_Rows() {
	let Root = Scratch("fresh");

	std::fs::create_dir_all(Root.join("sub")).expect("sub");

	std::fs::create_dir_all(Root.join("sub").join("Target")).expect("skip");

	std::fs::create_dir_all(Root.join("glob")).expect("glob");

	std::fs::write(Root.join("a.txt"), b"alpha").expect("a");

	std::fs::write(Root.join("sub").join("b.txt"), b"beta").expect("b");

	std::fs::write(Root.join("sub").join("Target").join("ignored.txt"), b"no")
		.expect("ignored");

	std::fs::write(Root.join("glob").join("one.rs"), b"one").expect("one");

	std::fs::write(Root.join("glob").join("two.rs"), b"two").expect("two");

	std::fs::write(Root.join("glob").join("other.txt"), b"other")
		.expect("other");

	std::fs::write(Root.join("out.txt"), b"output").expect("out");

	let File_Row = DigestRow::From_File(&Root, "a.txt").expect("file row");

	let Directory_Row =
		DigestRow::From_Directory(&Root, "sub").expect("directory row");

	let Glob_Row = DigestRow::From_Glob(&Root, "glob/*.rs").expect("glob row");

	// The directory digest is the canonical sorted row stream, pruning the
	// build directory name `Target` at any depth.
	let Expected_Rows =
		format!("b.txt\0{}\n", Hosted::Digest::Bytes::Fn(b"beta"));

	assert_eq!(
		Directory_Row.SHA256,
		Hosted::Digest::Bytes::Fn(Expected_Rows.as_bytes())
	);

	assert_eq!(Directory_Row.Bytes, 4);

	assert_eq!(Glob_Row.Bytes, 6);

	let Expected_Glob_Rows = format!(
		"glob/one.rs\0{}\nglob/two.rs\0{}\n",
		Hosted::Digest::Bytes::Fn(b"one"),
		Hosted::Digest::Bytes::Fn(b"two")
	);

	assert_eq!(
		Glob_Row.SHA256,
		Hosted::Digest::Bytes::Fn(Expected_Glob_Rows.as_bytes())
	);

	let Output_Row = DigestRow::From_File(&Root, "out.txt")
		.expect("output row")
		.With_Policy("CheckedIn");

	let mut Section_Row = DigestRow::From_Text("out.txt#fragment", "output");

	Section_Row.Kind = String::from("Section");

	Section_Row.Policy = String::from("CheckedIn");

	let mut Certificate = Sample(
		vec![File_Row, Directory_Row, Glob_Row],
		vec![Output_Row, Section_Row],
	);

	assert!(Verify(&Certificate).is_empty(), "{:?}", Verify(&Certificate));

	assert!(
		Fresh(&Certificate, &Root).is_empty(),
		"{:?}",
		Fresh(&Certificate, &Root)
	);

	// Legacy glob rows recorded `0` bytes as an unspecified byte count; the
	// digest still verifies while the count stays optional.
	let mut Legacy_Glob = Certificate.clone();

	Legacy_Glob.Inputs[2].Bytes = 0;

	assert!(
		Fresh(&Legacy_Glob, &Root).is_empty(),
		"{:?}",
		Fresh(&Legacy_Glob, &Root)
	);

	// Stale file input.
	std::fs::write(Root.join("a.txt"), b"alpha changed").expect("a2");

	let Problems = Fresh(&Certificate, &Root);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "StaleInput" && Each.Path == "a.txt")
	);

	// New file inside a directory changes the tree digest.
	std::fs::write(Root.join("sub").join("c.txt"), b"gamma").expect("c");

	let Problems = Fresh(&Certificate, &Root);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "StaleInput" && Each.Path == "sub")
	);

	// New matching file changes the glob digest.
	std::fs::write(Root.join("glob").join("three.rs"), b"three")
		.expect("three");

	let Problems = Fresh(&Certificate, &Root);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "StaleInput" && Each.Path == "glob/*.rs")
	);

	// Drifted output is reported for both the File and Section rows.
	std::fs::write(Root.join("out.txt"), b"output drifted").expect("out2");

	let Problems = Fresh(&Certificate, &Root);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "DriftedOutput" && Each.Path == "out.txt")
	);

	assert!(Problems.iter().any(|Each| {
		Each.Code == "DriftedOutput" && Each.Path == "out.txt#fragment"
	}));

	// Missing directory input and missing output.
	std::fs::remove_dir_all(Root.join("sub")).expect("remove sub");

	std::fs::remove_file(Root.join("out.txt")).expect("remove out");

	let Problems = Fresh(&Certificate, &Root);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "MissingInput" && Each.Path == "sub")
	);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.Code == "MissingOutput" && Each.Path == "out.txt")
	);

	// BuildOnly missing outputs are exempt; Missing rows report missing.
	Certificate.Outputs = vec![
		DigestRow {
			Path: String::from("build/artifact.bin"),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(b"x"),

			Bytes: 1,

			Policy: String::from("BuildOnly"),
		},
		DigestRow {
			Path: String::from("gone.bin"),

			Kind: String::from("Missing"),

			SHA256: String::new(),

			Bytes: 0,

			Policy: String::from("CheckedIn"),
		},
	];

	Certificate.Inputs = vec![DigestRow {
		Path: String::from("missing.txt"),

		Kind: String::from("Missing"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}];

	let Problems = Fresh(&Certificate, &Root);

	assert!(!Problems.iter().any(|Each| Each.Path == "build/artifact.bin"));

	assert!(Problems.iter().any(|Each| {
		Each.Code == "MissingInput" && Each.Path == "missing.txt"
	}));

	assert!(Problems.iter().any(|Each| {
		Each.Code == "MissingOutput" && Each.Path == "gone.bin"
	}));

	Clean(&Root);
}

#[test]
fn Batch_Verify_And_Fresh_Preserve_Order() {
	let Root = Scratch("batch");

	std::fs::write(Root.join("in.txt"), b"input").expect("in");

	let Good = Sample(
		vec![DigestRow::From_File(&Root, "in.txt").expect("row")],
		Vec::new(),
	);

	let Bad = Sample(
		vec![DigestRow {
			Path: String::from("in.txt"),
			Kind: String::from("File"),
			SHA256: Hosted::Digest::Bytes::Fn(b"other"),
			Bytes: 5,
			Policy: String::new(),
		}],
		Vec::new(),
	);

	std::fs::write(Root.join("good.json"), JSON(&Good).expect("json"))
		.expect("good");

	std::fs::write(Root.join("bad.json"), JSON(&Bad).expect("json"))
		.expect("bad");

	let Batch = Verify_Artifact_Batch(&Root, &["good.json", "bad.json"]);

	assert_eq!(Batch.len(), 2);

	assert!(Batch[0].as_ref().expect("good ok").is_empty());

	assert!(
		Batch[1]
			.as_ref()
			.expect("bad ok")
			.iter()
			.any(|Each| Each.Code == "StaleInput")
	);

	let Fresh_All = Fresh_Batch(&[&Good, &Bad], &Root);

	assert_eq!(Fresh_All.len(), 2);

	assert!(Fresh_All[0].is_empty());

	assert_eq!(Fresh_All[1].len(), 1);

	Clean(&Root);
}

#[test]
fn Fresh_With_Resolves_Generator_Owned_Glob_Digest() {
	let Root = Scratch("resolver");

	std::fs::create_dir_all(Root.join("glob")).expect("glob");

	std::fs::write(Root.join("glob").join("a.rs"), b"one").expect("a");

	let Composite = Hosted::Digest::Bytes::Fn(b"composite-json-digest");

	let Certificate = Sample(
		vec![DigestRow {
			Path: String::from("glob/*.rs"),
			Kind: String::from("Glob"),
			SHA256: Composite.clone(),
			Bytes: 0,
			Policy: String::new(),
		}],
		Vec::new(),
	);

	assert!(
		Fresh(&Certificate, &Root).iter().any(|Each| Each.Code == "StaleInput")
	);

	let Resolved = Fresh_With(&Certificate, &Root, |Row, _| {
		if Row.Kind == "Glob" { Some(Ok((Composite.clone(), 0))) } else { None }
	});

	assert!(Resolved.is_empty(), "{Resolved:?}");

	Clean(&Root);
}

#[test]
fn Generator_Authority_Checks_Domain_And_Generator() {
	let Certificate = Sample(Vec::new(), Vec::new());

	assert!(Check_Generator(&Certificate, "Hosted Test Generator").is_none());

	assert_eq!(
		Check_Generator(&Certificate, "Other Generator")
			.expect("mismatch")
			.Code,
		"GeneratorMismatch"
	);

	assert_eq!(
		Check_Generator(&Certificate, "").expect("empty").Code,
		"GeneratorAuthority"
	);

	let Matching = Authority::New("Test.Certificate", "Hosted Test Generator");

	assert!(Verify_Authority(&Certificate, &Matching).is_empty());

	let Wrong = Authority::New("Other.Domain", "Other Generator");

	let Problems = Verify_Authority(&Certificate, &Wrong);

	assert!(Problems.iter().any(|Each| Each.Code == "DomainMismatch"));

	assert!(Problems.iter().any(|Each| Each.Code == "GeneratorMismatch"));
}

#[path = "Certificate/DeclaredRowsAndOutputStateMatchLedgerVocabulary.rs"]
pub mod DeclaredRowsAndOutputStateMatchLedgerVocabulary;

#[path = "Certificate/ResolverRowStateAndSessionMatchFreshness.rs"]
pub mod ResolverRowStateAndSessionMatchFreshness;

#[path = "Certificate/RowStatePreservesUnreadableDigestConventions.rs"]
pub mod RowStatePreservesUnreadableDigestConventions;
