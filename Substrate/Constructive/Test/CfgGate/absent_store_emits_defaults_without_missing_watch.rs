//! # Constructive::Test::CfgGate::absent_store_emits_defaults_without_missing_watch

/// An absent store falls back to compiled-in defaults and emits no missing
/// watch; an existing store path is watched so a change reruns the script.
#[test]
fn Fn() {
	let Root = std::env::temp_dir().join(format!(
		"land-cfg-gate-absent-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("dir");

	let Missing = Root.join("Knowledge.redb");

	let mut Directives = Build::New();

	let Answer = Constructive::Emit::Cfg::Emit_Cfg_Flags::Fn(&mut Directives, &Missing);

	assert!(Answer.is_ok(), "absent store falls back to defaults: {Answer:?}");

	assert!(
		Directives.Rerun.is_empty(),
		"an absent store must not be watched: {:?}",
		Directives.Rerun
	);

	std::fs::write(&Missing, b"not a redb store").expect("write store placeholder");

	let mut Present = Build::New();

	let _ = Constructive::Emit::Cfg::Emit_Cfg_Flags::Fn(&mut Present, &Missing);

	assert!(
		Present.Rerun.iter().any(|Each| Each.ends_with("Knowledge.redb")),
		"an existing store path must be watched: {:?}",
		Present.Rerun
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Compositional::Build::Build::Struct as Build;
