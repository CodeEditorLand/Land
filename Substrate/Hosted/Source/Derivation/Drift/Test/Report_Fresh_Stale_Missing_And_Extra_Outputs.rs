//! # Hosted::Derivation::Drift::Test::Report_Fresh_Stale_Missing_And_Extra_Outputs: report fresh, stale, missing and extra outputs

#[test]
fn Fn() {
	let Root = Scratch("outputs");

	let Directory = Root.join("Generated");

	std::fs::create_dir_all(&Directory).expect("create generated");

	let Fresh_Path = Directory.join("Fresh.txt");

	std::fs::write(&Fresh_Path, "fresh\n").expect("write fresh");

	let Stale_Path = Directory.join("Stale.txt");

	std::fs::write(&Stale_Path, "old\n").expect("write stale");

	let Missing_Path = Directory.join("Missing.txt");

	std::fs::write(Directory.join("Extra.txt"), "extra\n")
		.expect("write extra");

	let Outputs = vec![
		Artifact::New(&Fresh_Path, "fresh\n"),
		Artifact::New(&Stale_Path, "new\n"),
		Artifact::New(&Missing_Path, "missing\n"),
	];

	let Generator = Sample();

	let Report = Verify(
		&Declaration::New(&Root, &Generator)
			.With_Outputs(Outputs)
			.With_Scopes(&["Generated"]),
	);

	let Kinds: Vec<Kind> =
		Report.Findings.iter().map(|Each| Each.Kind).collect();

	assert!(Kinds.contains(&Kind::StaleOutput));

	assert!(Kinds.contains(&Kind::MissingOutput));

	assert!(Kinds.contains(&Kind::ExtraOutput));

	assert_eq!(
		Report
			.Findings
			.iter()
			.filter(|Each| Each.Kind == Kind::StaleOutput)
			.count(),
		1
	);

	let Fresh_State = Report
		.Artifacts
		.iter()
		.find(|Each| Each.Path == Fresh_Path)
		.map(|Each| &Each.State);

	assert_eq!(Fresh_State, Some(&State::Fresh));

	assert!(
		Report.Findings.iter().all(|Each| Each.Regen == "Maintain Test")
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Derivation::Artifact;

use super::{Sample::Fn as Sample, Scratch::Fn as Scratch};
use super::super::{
	Artifact::State::Enum as State,
	Declaration::{Struct as Declaration, Verify::Fn as Verify},
	Finding::Kind::Enum as Kind,
};
