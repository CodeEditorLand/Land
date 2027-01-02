//! # Hosted::Derivation::Drift::Test::Resolve_Section_Certificate_And_Input_Rows: resolve section certificate and input rows through the caller resolver

#[test]
fn Fn() {
	let Root = Scratch("resolver");

	let Generator = Sample();

	let Key = crate::Derivation::Key::Of(&[b"hosted-drift-resolver-test"]);

	let Section = String::from("Target/Knowledge.redb#commands");

	let Resolved_Bytes = b"resolved-section-bytes";

	let SHA = crate::Digest::Bytes::Fn(Resolved_Bytes);

	let Row = DigestRow {
		Path: Section.clone(),

		Kind: String::from("File"),

		SHA256: SHA.clone(),

		Bytes: 0,

		Policy: String::new(),
	};

	let mut Certificate =
		crate::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Certificate.Inputs = vec![Row.clone()];

	Certificate.Invariants = vec![crate::Certificate::Invariant {
		ID: String::from("ok"),

		Ok: true,

		Detail: String::from("ok"),
	}];

	let Text = crate::Provenance::Emit::JSON(&Certificate)
		.expect("render certificate");

	let Relative = "Certificate.json";

	std::fs::write(Root.join(Relative), &Text).expect("write certificate");

	let Declaration = Declaration::New(&Root, &Generator)
		.With_Certificate(Relative)
		.With_Fresh_Certificate(Certificate.clone());

	let Canonical = Verify(&Declaration);

	assert!(
		Canonical.Findings.iter().any(|Each| {
			Each.Kind == Kind::CertificateProblem
				&& Each.Detail.contains("MissingInput")
		}),
		"without a resolver a section row is a missing file: {:?}",
		Canonical.Findings
	);

	let Resolved =
		Verify_With(&Declaration, |Candidate: &DigestRow, _: &Path| {
			match Candidate.Path == Section {
				true => {
					Some(Ok((SHA.clone(), Resolved_Bytes.len() as u64)))
				},

				false => None,
			}
		});

	assert!(Resolved.Is_Fresh(), "{:?}", Resolved.Findings);

	let Wrong = Verify_With(&Declaration, |_, _| {
		Some(Ok((crate::Digest::Bytes::Fn(b"wrong"), 5)))
	});

	assert!(
		Wrong.Findings.iter().any(|Each| {
			Each.Kind == Kind::CertificateProblem
				&& Each.Detail.contains("StaleInput")
		}),
		"{:?}",
		Wrong.Findings
	);

	let Unreadable = Verify_With(&Declaration, |_, _| {
		Some(Err(String::from("contribution fact is absent")))
	});

	assert!(
		Unreadable.Findings.iter().any(|Each| {
			Each.Kind == Kind::CertificateProblem
				&& Each.Detail.contains("UnreadableInput")
				&& Each.Detail.contains("contribution fact is absent")
		}),
		"{:?}",
		Unreadable.Findings
	);

	let Input_Only =
		Declaration::New(&Root, &Generator).With_Inputs(vec![Row]);

	let Canonical_Input = Verify(&Input_Only);

	assert!(
		Canonical_Input
			.Findings
			.iter()
			.any(|Each| Each.Kind == Kind::MissingInput),
		"{:?}",
		Canonical_Input.Findings
	);

	let Resolved_Input =
		Verify_With(&Input_Only, |Candidate: &DigestRow, _: &Path| {
			match Candidate.Path == Section {
				true => {
					Some(Ok((SHA.clone(), Resolved_Bytes.len() as u64)))
				},

				false => None,
			}
		});

	assert!(Resolved_Input.Is_Fresh(), "{:?}", Resolved_Input.Findings);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;

use crate::Certificate::DigestRow;

use super::{Sample::Fn as Sample, Scratch::Fn as Scratch};
use super::super::Declaration::{
	Struct as Declaration,
	Verify::Fn as Verify,
	Verify_With::Fn as Verify_With,
};
use super::super::Finding::Kind::Enum as Kind;
