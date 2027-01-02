//! # Hosted::Derivation::Drift::Test::Accept_Fresh_Emit_And_Report_Drift_From_Certificate: accept a fresh certificate and report certificate drift

#[test]
fn Fn() {
	let Root = Scratch("certificate");

	let Generator = Sample();

	let Key = crate::Derivation::Key::Of(&[b"hosted-drift-test"]);

	let mut Certificate =
		crate::Provenance::Emit::Draft(&Generator, &Key, &[]);

	let Output_Path = Root.join("Out.txt");

	std::fs::write(&Output_Path, "out\n").expect("write output");

	Certificate.Outputs = vec![
		DigestRow::From_Text("Out.txt", "out\n").With_Policy("CheckedIn"),
	];

	Certificate.Invariants = vec![crate::Certificate::Invariant {
		ID: String::from("ok"),

		Ok: true,

		Detail: String::from("ok"),
	}];

	let Text = crate::Provenance::Emit::JSON(&Certificate)
		.expect("render certificate");

	let Relative = "Certificate.json";

	std::fs::write(Root.join(Relative), &Text).expect("write certificate");

	let Fresh =
		Verify_Certificate(&Root, Relative, &Certificate, &Generator);

	assert!(Fresh.is_empty(), "{Fresh:?}");

	let mut Other = Certificate.clone();

	Other
		.Metadata
		.insert(String::from("Changed"), serde_json::Value::Bool(true));

	let Drifted_Fresh =
		Verify_Certificate(&Root, Relative, &Other, &Generator);

	assert!(
		Drifted_Fresh
			.iter()
			.any(|Each| Each.Kind == Kind::CertificateDrift),
		"{Drifted_Fresh:?}"
	);

	std::fs::write(&Output_Path, "drifted\n").expect("drift output");

	let Drifted =
		Verify_Certificate(&Root, Relative, &Certificate, &Generator);

	assert!(
		Drifted.iter().any(|Each| Each.Kind == Kind::CertificateProblem),
		"{Drifted:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Certificate::DigestRow;

use super::{Sample::Fn as Sample, Scratch::Fn as Scratch};
use super::super::Certificate::Verify_Certificate::Fn as Verify_Certificate;
use super::super::Finding::Kind::Enum as Kind;
