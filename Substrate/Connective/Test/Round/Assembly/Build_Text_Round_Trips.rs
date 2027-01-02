//! # Connective::Test::Round::Build_Text_Round_Trips: build text round trips

#[test]
fn Fn() {
	let mut Build = Compositional::Build::Build::BuildBuild::New();

	Build
		.Watch("Cargo.toml")
		.Check("land_cap_window")
		.Flag("alpha")
		.Value("mode", "fast");

	let Text = Build.Text();

	let Parsed =
		Compositional::Build::Build::BuildBuild::Parse(&Text).expect("parse");

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Build.Digest());

	assert!(Parsed.Validate().is_ok());

	let mut Exact = Compositional::Build::Build::BuildBuild::New();

	Exact.Watch_Exact("Cargo.toml").Watch_Exact("Cargo.toml");

	assert_eq!(Exact.Lines().len(), 2);
}
