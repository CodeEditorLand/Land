//! # Factory::Test::Library::Build::Build_Emitter_Writes_Out_Dir: build emitter
//!
//! ## Contract
//!
//! - `Factory::Build::Expand::Fn` expands an authored file into the output
//!   directory under `Factory/`.

#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("FactoryBuildProbe-{}", std::process::id()));

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	std::fs::create_dir_all(&Authored).expect("authored dir");

	std::fs::write(
		Authored.join("Library.rs"),

		r#"pub fn f(Param:&serde_json::Value) -> &str {
	T!(Param |> Key("value") |> Texted |> Or("fallback"))
}"#,
	)
	.expect("authored file");

	let Summary = Factory::Build::Expand::Fn(
		Authored.to_str().expect("path"),

		Out.to_str().expect("path"),

		&["Library.rs"],
	)
	.expect("build expands");

	assert!(Summary.Changed >= 1, "{Summary:?}");

	let Generated = std::fs::read_to_string(Out.join("Factory/Library.rs"))
		.expect("generated");

	assert!(Has(&Generated, "(Param).get(\"value\")"), "{Generated}");

	assert!(!Generated.contains("T!("), "{Generated}");

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Has::Fn as Has;
