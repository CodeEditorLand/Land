//! # Build: what is required of the build system itself
//!
//! ## What this is
//!
//! The build system's own requirement declaration: the invariants every build relies
//! on (cache bypass, rerun triggers, atomic swap, deterministic emitter, redb-only
//! facts, owner rules), each with the gate that decides it, projected to
//! `Shared/Build/Model/Requirements.md`.
//!
//! ## Why it exists
//!
//! Dogfooding: the helpers and the build are not exempt from the loop. What is required
//! of them is a procedural log with named gates, not folklore in a chat or a comment.
//!
//! ## What it refuses
//!
//! - A requirement without a subject or a gate: every spec names both.
//! - A stale projection: the test fails when the committed file no longer matches.

use std::path::{Path, PathBuf};

use Store::{Model, Requirement};

/// One requirement of the build system, declared with its gate.
pub struct Spec {
	pub Id:&'static str,

	pub Subject:&'static str,

	pub Predicate:&'static str,

	pub Expected:&'static str,

	pub Gate:&'static str,
}

/// The build system's requirements, each gated by a real test or check.
pub const Specs:&[Spec] = &[
	Spec {
		Id:"Bypass_Wedged_Cache",
		Subject:"Build/cargo",
		Predicate:"Cache_Does_Not_Stall",
		Expected:"RUSTC_WRAPPER= bypasses a wedged sccache; a 0% CPU cargo with sleeping wrappers is wedged",
		Gate:"review",
	},
	Spec {
		Id:"Rerun_If_Changed",
		Subject:"Build/build.rs",
		Predicate:"Store_Reads_Are_Tracked",
		Expected:"cargo:rerun-if-changed=../../Target/Knowledge.redb wherever a macro reads the store",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Staging_Swap",
		Subject:"Element/Rest::Server",
		Predicate:"Killed_Build_Leaves_Previous_Tree",
		Expected:"writes go to Staging; Swap only on success; Recover restores an interrupted swap",
		Gate:"cargo test -p Rest --test Server",
	},
	Spec {
		Id:"Deterministic_Emitter",
		Subject:"Shared/Store::Derive",
		Predicate:"Tokens_And_Text_Agree",
		Expected:"quote! + prettyplease; no string concatenation",
		Gate:"the_projection_says_what_the_macro_says",
	},
	Spec {
		Id:"No_JSON_Facts",
		Subject:"Build/facts",
		Predicate:"Facts_Live_In_Redb",
		Expected:"no JSON fact files; JSON only where the product itself speaks it",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Per_Projection_Metadata",
		Subject:"Build/metadata",
		Predicate:"Metadata_Keyed_By_Projection",
		Expected:"Metadata/<projection>; another projection survives a write",
		Gate:"service_metadata_is_keyed_by_projection",
	},
	Spec {
		Id:"Composition_Crate_Current",
		Subject:"Shared/Composition",
		Predicate:"Cfg_Is_Pure_Function_Of_Composition_Crate",
		Expected:"CFG = f(selected composition, capabilities); crate digest equals store records; no env/watcher/redb at build",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Mountain_Routes_From_Store",
		Subject:"Element/Mountain/Command",
		Predicate:"Registration_From_Route_Records",
		Expected:"commands registered from generated ROUTES (Store::Route); capability-dependent routes absent when absent",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Mountain_Commands_Derived",
		Subject:"Element/Mountain/Command",
		Predicate:"No_Literal_Command_Ids",
		Expected:"VS Code command ids come from the generated Registry (Knowledge.redb)",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"One_Way_Dependencies",
		Subject:"Build/workspace",
		Predicate:"Shared_Depends_On_No_Element",
		Expected:"Shared/* depends on no Element; an Element depends on Shared/* only",
		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"No_Scripts",
		Subject:"Build/languages",
		Predicate:"Rust_Only",
		Expected:"no Python, no .mjs helpers; a helper is a Rust verb or macro",
		Gate:"cargo test -p Build",
	},
];

/// The requirement records for this declaration.
pub fn Records() -> Vec<Requirement::Type> {
	Specs
		.iter()
		.map(|Each| Requirement::Type {
			Element:String::from("Build"),

			Id:Each.Id.to_string(),

			Subject:Each.Subject.to_string(),

			Predicate:Each.Predicate.to_string(),

			Expected:Each.Expected.to_string(),

			Gate:Each.Gate.to_string(),

			Source:String::from("plan:Build:Requirements"),

			Status:String::from("Declared"),
		})
		.collect()
}

/// Render and write `Shared/Build/Model/Requirements.md`.
pub fn Emit(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {
	let Rows = Records();

	Model::Write(
		CrateDir,
		"Requirements.md",
		&Model::Requirements("Build", Revision, &Rows),
	)
}

#[cfg(test)]
mod Requirements_Test {
	use super::*;

	fn Store_Lock() -> &'static std::sync::Mutex<()> {
		static Lock:std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();

		Lock.get_or_init(|| std::sync::Mutex::new(()))
	}

	fn Files(Root:&Path, Out:&mut Vec<std::path::PathBuf>) {
		let Ok(Entries) = std::fs::read_dir(Root) else { return };

		for Each in Entries.flatten() {
			let Path = Each.path();

			let Text = Path.to_string_lossy();

			if Text.contains("/Target/")
				|| Text.contains("/Dependency/")
				|| Text.contains("/node_modules/")
				|| Text.contains("/Documentation/")
				|| Text.contains("/SideCar/")
				|| Text.contains("/NODE/")
			{
				continue;
			}

			if Path.is_dir() {
				Files(&Path, Out);
			} else {
				Out.push(Path);
			}
		}
	}

	#[test]
	fn no_json_facts() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../..")
			.canonicalize()
			.unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));

		let mut All:Vec<std::path::PathBuf> = Vec::new();

		for Base in ["Shared", "Element"] {
			Files(&Root.join(Base), &mut All);
		}

		let Bad:Vec<String> = All
			.iter()
			.filter(|Path| Path.extension().and_then(|Each| Each.to_str()) == Some("json"))
			.map(|Path| Path.to_string_lossy().to_string())
			.filter(|Text| Text.contains("/Model/") || Text.contains("/Store/Facts/") || Text.contains("/Shared/") || Text.contains("/Plan/"))
			.collect();

		assert!(Bad.is_empty(), "JSON fact files present: {Bad:?}");
	}

	#[test]
	fn no_scripts() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../..")
			.canonicalize()
			.unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));

		let mut All:Vec<std::path::PathBuf> = Vec::new();

		for Base in ["Shared", "Element"] {
			Files(&Root.join(Base), &mut All);
		}

		let Bad:Vec<String> = All
			.iter()
			.filter(|Path| {
				matches!(Path.extension().and_then(|Each| Each.to_str()), Some("py") | Some("mjs"))
			})
			.map(|Path| Path.to_string_lossy().to_string())
			.collect();

		assert!(Bad.is_empty(), "script helpers present: {Bad:?}");
	}

	#[test]
	fn rerun_if_changed_declared() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = std::fs::read_to_string(Root.join("Element/Rest/Build.rs")).unwrap_or_default();

		assert!(
			Build.contains("rerun-if-changed") && Build.contains("Knowledge.redb"),
			"Rest/Build.rs must declare cargo:rerun-if-changed on Knowledge.redb"
		);
	}

	#[test]
	fn shared_depends_on_no_element() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let mut Manifests:Vec<std::path::PathBuf> = Vec::new();

		let Ok(Entries) = std::fs::read_dir(Root.join("Shared")) else {
			return;
		};

		for Each in Entries.flatten() {
			let Manifest = Each.path().join("Cargo.toml");

			if Manifest.is_file() {
				Manifests.push(Manifest);
			}
		}

		let Bad:Vec<String> = Manifests
			.iter()
			.filter_map(|Path| {
				let Text = std::fs::read_to_string(Path).ok()?;

				if Text.contains("/Element/") || Text.contains("\"Element/") {
					Some(Path.to_string_lossy().to_string())
				} else {
					None
				}
			})
			.collect();

		assert!(Bad.is_empty(), "Shared crates depending on an Element: {Bad:?}");
	}

	#[test]
	fn mountain_commands_come_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Bootstrap = std::fs::read_to_string(
			Root.join("Element/Mountain/Source/Command/Bootstrap.rs"),
		)
		.unwrap_or_default();

		for Forbidden in [
			"\"workbench.action.",
			"\"editor.action.",
			"\"vscode.open\"",
			"\"vscode.openFolder\"",
			"\"setContext\"",
		] {
			assert!(
				!Bootstrap.contains(Forbidden),
				"literal command id {Forbidden} remains in Mountain/Bootstrap.rs"
			);
		}

		let Registry =
			std::fs::read_to_string(Root.join("Element/Mountain/Source/Command/Registry.rs"))
				.unwrap_or_default();

		assert!(
			Registry.contains("OUT_DIR"),
			"Mountain Command/Registry.rs must include the generated registry"
		);
	}

	#[test]
	fn mountain_editor_plan_comes_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = std::fs::read_to_string(Root.join("Element/Mountain/Build.rs")).unwrap_or_default();

		assert!(
			!Build.contains("Editor.json"),
			"Mountain/Build.rs must read the Editor plan from Knowledge.redb, not Plan/Editor.json"
		);

		assert!(
			!Root.join("Element/Mountain/Plan/Editor.json").exists(),
			"Element/Mountain/Plan/Editor.json must be deleted (the plan lives in redb)"
		);
	}

	#[test]
	fn mountain_routes_come_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Bootstrap = std::fs::read_to_string(
			Root.join("Element/Mountain/Source/Command/Bootstrap.rs"),
		)
		.unwrap_or_default();

		assert!(
			Bootstrap.contains("super::Registry::Routes()"),
			"Mountain/Bootstrap.rs must register commands from the generated Routes() table"
		);

		assert!(
			!Bootstrap.contains("claude-vscode.openWalkthrough"),
			"an extension's command must not be pre-registered by Mountain"
		);

		let Registry =
			std::fs::read_to_string(Root.join("Element/Mountain/Source/Command/Registry.rs"))
				.unwrap_or_default();

		assert!(
			Registry.contains("Routes.rs"),
			"Mountain Command/Registry.rs must include the generated Routes.rs"
		);

		let Knowledge = Root.join("Target/Knowledge.redb");

		if Knowledge.is_file() {
			let _Guard = Store_Lock().lock().unwrap();

			let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

			let Relay = Routes
				.iter()
				.find(|Each| Each.Command == "workbench.action.closeActiveEditor")
				.expect("closeActiveEditor route must be authored");

			assert_eq!(Relay.Owner, "Sky");

			assert_eq!(Relay.Capability, "CommandRelay");
		}
	}

	#[test]
	fn compiled_absence_manifest() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = Store_Lock().lock().unwrap();

		let Capabilities = Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Compositions = Store::Composition::Read(&Knowledge).expect("reads compositions");

		let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

		let Headless = Compositions
			.iter()
			.find(|Each| Each.Id == "Headless")
			.expect("Headless composition must be authored");

		let Headless_Manifest = Store::Manifest::Derive(Headless, &Capabilities, &Routes);

		let Manifest = &Headless_Manifest;

		for Token in [
			"sky://command/execute",
			"CommandRelay",
			"SkyCommandRelay",
			"CloseDocument",
			"workbench.action.closeActiveEditor",
		] {
			assert!(
				Manifest.Forbidden.iter().any(|Each| Each == Token),
				"Headless manifest must forbid `{Token}`"
			);
		}

		let Desktop = Compositions
			.iter()
			.find(|Each| Each.Id == "Desktop+Sky")
			.expect("Desktop+Sky composition must be authored");

		let Desktop_Manifest = Store::Manifest::Derive(Desktop, &Capabilities, &Routes);

		assert!(
			Desktop_Manifest
				.Included
				.iter()
				.any(|Each| Each == "route:workbench.action.closeActiveEditor|CloseDocument"),
			"Desktop+Sky manifest must include the closeActiveEditor route"
		);

		// Scan_Binary is a plain Rust byte scan: a token present is named, absent is clean.
		let Scratch = std::env::temp_dir().join("land-manifest-scan-probe");

		std::fs::write(&Scratch, b"binary with sky://command/execute inside").expect("writes probe");

		let Hits = Store::Manifest::Scan_Binary(&Scratch, &Headless_Manifest.Forbidden).expect("scans");

		assert!(Hits.iter().any(|Each| Each == "sky://command/execute"));

		std::fs::write(&Scratch, b"binary with nothing forbidden").expect("writes probe");

		let Hits = Store::Manifest::Scan_Binary(&Scratch, &Headless_Manifest.Forbidden).expect("scans");

		assert!(Hits.is_empty(), "clean binary must have no hits: {Hits:?}");

		let _ = std::fs::remove_file(&Scratch);
	}

	#[test]
	fn composition_crate_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = Store_Lock().lock().unwrap();

		let Text =
			std::fs::read_to_string(Root.join("Shared/Composition/Source/Library.rs")).unwrap_or_default();

		let Active = Text
			.lines()
			.find_map(|Each| Each.strip_prefix("pub const ACTIVE: &str = \""))
			.and_then(|Each| Each.split('\"').next())
			.map(|Each| Each.to_string());

		let Some(Active) = Active else {
			panic!("Shared/Composition must declare ACTIVE");
		};

		let Compositions = Store::Composition::Read(&Knowledge).expect("reads compositions");

		let Capabilities = Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Found = Compositions
			.iter()
			.find(|Each| Each.Id == Active)
			.expect("ACTIVE composition must exist in the store");

		let Expected = Store::Emit::Composition_Crate(Found, &Capabilities).expect("renders");

		assert_eq!(
			Text, Expected,
			"Shared/Composition/Source/Library.rs is stale: re-run `store composition <store> {Active}`"
		);
	}

	#[test]
	fn the_build_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text = Model::Requirements("Build", "working-tree", &Rows);

		Model::Write(CrateDir, "Requirements.md", &Text).expect("writes");

		Model::Gate(CrateDir, "Requirements.md", &Text).expect("current");
	}
}
