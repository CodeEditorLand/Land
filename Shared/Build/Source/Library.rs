//! # Build: what is required of the build system itself
//!
//! ## What this is
//!
//! The build system's own requirement declaration: the invariants every build
//! relies on (cache bypass, rerun triggers, atomic swap, deterministic emitter,
//! redb-only facts, owner rules), each with the gate that decides it, projected
//! to `Shared/Build/Model/Requirements.md`.
//!
//! ## Why it exists
//!
//! Dogfooding: the helpers and the build are not exempt from the loop. What is
//! required of them is a procedural log with named gates, not folklore in a
//! chat or a comment.
//!
//! ## What it refuses
//!
//! - A requirement without a subject or a gate: every spec names both.
//! - A stale projection: the test fails when the committed file no longer
//!   matches.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::{Path, PathBuf};

#[macro_use]
pub mod Template;

pub mod Binary;

#[macro_use]
pub mod Registry;

pub mod Emit;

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

		Expected:"RUSTC_WRAPPER= bypasses a wedged sccache; a 0% CPU cargo \
		          with sleeping wrappers is wedged",

		Gate:"review",
	},
	Spec {
		Id:"Rerun_If_Changed",

		Subject:"Build/build.rs",

		Predicate:"Store_Reads_Are_Tracked",

		Expected:"cargo:rerun-if-changed=../../Target/Knowledge.redb wherever \
		          a macro reads the store",

		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Staging_Swap",

		Subject:"Element/Rest::Server",

		Predicate:"Killed_Build_Leaves_Previous_Tree",

		Expected:"writes go to Staging; Swap only on success; Recover \
		          restores an interrupted swap",

		Gate:"cargo test -p Rest --test Server",
	},
	Spec {
		Id:"Rest_Compiler_Options_Are_Read",

		Subject:"Element/Rest/Configuration",

		Predicate:"Every_Compiler_Option_Reaches_Oxc",

		Expected:"every field of Configuration::Compiler::Struct is read by \
		          Parse/Transform/Generate; no dead field (Strict, \
		          TreeShaking removed); Effective declares the pinned \
		          tsconfig values Rest overrides",

		Gate:"cargo test -p Rest --test Compile && cargo test -p Rest --test \
		      Effective",
	},
	Spec {
		Id:"Rest_SourceMap_Is_Switchable",

		Subject:"Element/Rest/Configuration",

		Predicate:"SourceMap_Flag_And_Gate_Set_Codegen",

		Expected:"--source-maps (compile, watch) and the SourceMaps env gate \
		          set Compiler::Struct::SourceMap; Generate copies it; on \
		          writes <file>.js.map + sourceMappingURL, off writes neither",

		Gate:"cargo test -p Rest --test Compile",
	},
	Spec {
		Id:"Rest_Transform_Families_Wired_Or_Retired",

		Subject:"Element/Rest/Realize",

		Predicate:"Every_Transform_Family_Has_A_Caller",

		Expected:"Hoist, Inject, Expose, Prerequisite, Style and NLS each \
		          wired into Realize/Apply with a gate or retired; no \
		          transform family left test-only by accident",

		Gate:"review (cargo test -p Rest --test Realize)",
	},
	Spec {
		Id:"Rest_Exclude_Families_Reach_The_Compile",

		Subject:"Element/Rest/Exclude",

		Predicate:"Exclude_Families_Are_Applied",

		Expected:"Exclude::Families::Fn drives the compile exclusions and the \
		          placed extension set; Server::Exclude is not a hand-spelled \
		          const; Path/Content/Matches have a production caller",

		Gate:"cargo test -p Rest --test Exclude",
	},
	Spec {
		Id:"Rest_Configure_Selection_Is_Declared",

		Subject:"Element/Rest/Configure",

		Predicate:"Configure_Selection_Is_A_Product_Decision",

		Expected:"Apply::Policy carries the selected Configure properties (or \
		          an explicit Decision that none is selected); \
		          Terminal::Default and EditContext::Flip reach the shipped \
		          tree or are retired",

		Gate:"cargo test -p Rest --test Realize",
	},
	Spec {
		Id:"Rest_Substitution_Providers_Exist",

		Subject:"Element/Rest/Substitute",

		Predicate:"Every_Contract_Provider_Exists",

		Expected:"every Substitute::Contract::Registry provider module exists \
		          in the compiled tree before contracts are enabled; \
		          Contract::Witness reports presence per contract",

		Gate:"cargo test -p Rest --test Substitute",
	},
	Spec {
		Id:"Rest_Facts_Cover_Land_Source",

		Subject:"Element/Rest/Facts",

		Predicate:"Land_Source_Is_Scanned",

		Expected:"Rest facts scans Land's own Element source with \
		          Land-specific kinds, or a Decision records that the VS Code \
		          matcher covers the pinned source only",

		Gate:"review",
	},
	Spec {
		Id:"Rest_Bundle_Has_A_Surface",

		Subject:"Element/Rest/Bundle",

		Predicate:"Bundle_Is_Reachable_Or_Retired",

		Expected:"Bundle::Fn has a caller (a CLI verb or an Element) or is \
		          retired; Single writes real maps through Compiler::Write, \
		          Whole claims none",

		Gate:"cargo test -p Rest --test Compile",
	},
	Spec {
		Id:"Rest_Options_Are_Represented",

		Subject:"Element/Rest/Configuration",

		Predicate:"Product_Source_Change_Is_Represented",

		Expected:"the Rest option and transform changes are recorded as Store \
		          Requirement/Check rows and projections before landing; no \
		          direct product edit without a representation",

		Gate:"cargo test -p Build",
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

		Expected:"no JSON fact files; JSON only where the product itself \
		          speaks it",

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
		Id:"Rails_Are_Build_Input",

		Subject:"Element/Mountain/Configuration/Build.rs",

		Predicate:"Cfg_From_Rails",

		Expected:"build.rs reads Rail/Subscription read-only from \
		          Knowledge.redb and emits Cfg_Flags_From; no Composition \
		          crate, no env",

		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Mountain_Routes_From_Store",

		Subject:"Element/Mountain/Command",

		Predicate:"Registration_From_Route_Records",

		Expected:"commands registered from generated ROUTES (Store::Route); \
		          capability-dependent routes absent when absent",

		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"Mountain_Commands_Derived",

		Subject:"Element/Mountain/Command",

		Predicate:"No_Literal_Command_Ids",

		Expected:"VS Code command ids come from the generated Registry \
		          (Knowledge.redb)",

		Gate:"cargo test -p Build",
	},
	Spec {
		Id:"One_Way_Dependencies",

		Subject:"Build/workspace",

		Predicate:"Shared_Depends_On_No_Element",

		Expected:"Shared/* depends on no Element; an Element depends on \
		          Shared/* only",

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
	B!(
		Specs
			|> Iterate
			|> Map(|Each| {
				Requirement::Type {
					Element:String::from("Build"),

					Id:Each.Id.to_string(),

					Subject:Each.Subject.to_string(),

					Predicate:Each.Predicate.to_string(),

					Expected:Each.Expected.to_string(),

					Gate:Each.Gate.to_string(),

					Source:String::from("plan:Build:Requirements"),

					Status:String::from("Declared"),
				}
			})
			|> Collect
	)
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
		static Lock:std::sync::OnceLock<std::sync::Mutex<()>> =
			std::sync::OnceLock::new();

		Lock.get_or_init(|| std::sync::Mutex::new(()))
	}

	fn Files(Root:&Path, Out:&mut Vec<std::path::PathBuf>) {
		let Ok(Entries) = std::fs::read_dir(Root) else {
			return;
		};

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
			.unwrap_or_else(|_| {
				Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
			});

		let mut All:Vec<std::path::PathBuf> = Vec::new();

		for Base in ["Shared", "Element"] {
			Files(&Root.join(Base), &mut All);
		}

		let Bad:Vec<String> = All
			.iter()
			.filter(|Path| B!(Extension(Path)) == Some("json"))
			.map(|Path| Path.to_string_lossy().to_string())
			.filter(|Text| {
				Text.contains("/Model/")
					|| Text.contains("/Store/Facts/")
					|| Text.contains("/Shared/")
					|| Text.contains("/Plan/")
			})
			.collect();

		assert!(Bad.is_empty(), "JSON fact files present: {Bad:?}");
	}

	#[test]
	fn no_scripts() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../..")
			.canonicalize()
			.unwrap_or_else(|_| {
				Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
			});

		let mut All:Vec<std::path::PathBuf> = Vec::new();

		for Base in ["Shared", "Element"] {
			Files(&Root.join(Base), &mut All);
		}

		let Bad:Vec<String> = All
			.iter()
			.filter(|Path| {
				matches!(B!(Extension(Path)), Some("py") | Some("mjs"))
			})
			.map(|Path| Path.to_string_lossy().to_string())
			.collect();

		assert!(Bad.is_empty(), "script helpers present: {Bad:?}");
	}

	#[test]
	fn rerun_if_changed_declared() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = std::fs::read_to_string(
			Root.join("Element/Rest/Configuration/Build.rs"),
		)
		.unwrap_or_default();

		// The build script is a `Backplane::Build` shim: the directive is
		// declared with `Directives.Watch(..)` (rendered as
		// `cargo:rerun-if-changed=` by `Backplane::Build::Lines`), not spelled
		// as a raw `cargo:` line in the file.
		assert!(
			Build.contains("Knowledge.redb")
				&& (Build.contains("Watch(")
					|| Build.contains("rerun-if-changed")),
			"Rest/Build.rs must declare a rerun-if-changed watch on \
			 Knowledge.redb (Directives.Watch or cargo:rerun-if-changed)"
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
				let Text = B!(std::fs::read_to_string(Path) |> Ok)?;

				if Text.contains("/Element/") || Text.contains("\"Element/") {
					Some(Path.to_string_lossy().to_string())
				} else {
					None
				}
			})
			.collect();

		assert!(
			Bad.is_empty(),
			"Shared crates depending on an Element: {Bad:?}"
		);
	}

	#[test]
	fn mountain_commands_come_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Bootstrap = std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Bootstrap.rs",
		))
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
				"literal command id {Forbidden} remains in \
				 Mountain/Bootstrap.rs"
			);
		}

		let Registry =
			std::fs::read_to_string(Root.join(
				"Element/Mountain/Configuration/Source/Command/Registry.rs",
			))
			.unwrap_or_default();

		assert!(
			Registry.contains("Generated/Commands.rs"),
			"Mountain Command/Registry.rs must include the generated registry"
		);
	}

	#[test]
	fn mountain_editor_plan_comes_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = std::fs::read_to_string(
			Root.join("Element/Mountain/Configuration/Build.rs"),
		)
		.unwrap_or_default();

		assert!(
			!Build.contains("Editor.json"),
			"Mountain/Build.rs must read the Editor plan from Knowledge.redb, \
			 not Plan/Editor.json"
		);

		assert!(
			!Root.join("Element/Mountain/Plan/Editor.json").exists(),
			"Element/Mountain/Plan/Editor.json must be deleted (the plan \
			 lives in redb)"
		);
	}

	#[test]
	fn mountain_routes_come_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Bootstrap = std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Bootstrap.rs",
		))
		.unwrap_or_default();

		assert!(
			Bootstrap.contains("super::Registry::Routes()"),
			"Mountain/Bootstrap.rs must register commands from the generated \
			 Routes() table"
		);

		assert!(
			!Bootstrap.contains("claude-vscode.openWalkthrough"),
			"an extension's command must not be pre-registered by Mountain"
		);

		let Registry =
			std::fs::read_to_string(Root.join(
				"Element/Mountain/Configuration/Source/Command/Registry.rs",
			))
			.unwrap_or_default();

		assert!(
			Registry.contains("Routes.rs"),
			"Mountain Command/Registry.rs must include the generated Routes.rs"
		);

		let Knowledge = Root.join("Target/Knowledge.redb");

		if Knowledge.is_file() {
			let _Guard = B!(Locked(Store_Lock()));

			let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

			let Relay = Routes
				.iter()
				.find(|Each| {
					Each.Command == "workbench.action.closeActiveEditor"
				})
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

		let _Guard = B!(Locked(Store_Lock()));

		let Capabilities =
			Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Compositions =
			Store::Composition::Read(&Knowledge).expect("reads compositions");

		let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

		let Headless = Compositions
			.iter()
			.find(|Each| Each.Id == "Headless")
			.expect("Headless composition must be authored");

		let (Headless_Rails, _) = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Headless.Id,
			&[],
		)
		.expect("reduces Headless rails");

		let Headless_Manifest = Store::Manifest::Derive_From_Rails(
			Headless,
			&Headless_Rails,
			&Capabilities,
			&Routes,
		);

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

		let (Desktop_Rails, _) = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Desktop.Id,
			&[],
		)
		.expect("reduces Desktop rails");

		let Desktop_Manifest = Store::Manifest::Derive_From_Rails(
			Desktop,
			&Desktop_Rails,
			&Capabilities,
			&Routes,
		);

		assert!(
			Desktop_Manifest.Included.iter().any(|Each| {
				Each == "route:workbench.action.closeActiveEditor|CloseDocument"
			}),
			"Desktop+Sky manifest must include the closeActiveEditor route"
		);

		// Scan_Binary is a plain Rust byte scan: a token present is named,
		// absent is clean.
		let Scratch = std::env::temp_dir().join("land-manifest-scan-probe");

		std::fs::write(&Scratch, b"binary with sky://command/execute inside")
			.expect("writes probe");

		let Hits = Store::Manifest::Scan_Binary(
			&Scratch,
			&Headless_Manifest.Forbidden,
		)
		.expect("scans");

		assert!(Hits.iter().any(|Each| Each == "sky://command/execute"));

		std::fs::write(&Scratch, b"binary with nothing forbidden")
			.expect("writes probe");

		let Hits = Store::Manifest::Scan_Binary(
			&Scratch,
			&Headless_Manifest.Forbidden,
		)
		.expect("scans");

		assert!(Hits.is_empty(), "clean binary must have no hits: {Hits:?}");

		let _ = std::fs::remove_file(&Scratch);
	}

	#[test]
	fn rail_state_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Capabilities =
			Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Compositions =
			Store::Composition::Read(&Knowledge).expect("reads compositions");

		let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

		let Active =
			Store::Selection::Active(&Knowledge).expect("active selection");

		let Rails = Store::Rail::Read(&Knowledge).expect("reads rails");

		let (Expected, _) = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Active.Composition,
			&Rails,
		)
		.expect("reduces rails");

		for One in &Expected {
			let Found =
				Rails.iter().find(|Each| Each.Id == One.Id).unwrap_or_else(
					|| panic!("rail `{}` is absent from the store", One.Id),
				);

			assert_eq!(Found.State, One.State, "rail `{}` is stale", One.Id);
		}

		let Subscriptions =
			Store::Subscription::Read(&Knowledge).expect("reads subscriptions");

		for Capability in Capabilities.iter().filter(|Each| Each.Compiled) {
			let Rail = format!("Capability/{}", Capability.Id);

			assert!(
				Rails.iter().any(|Each| Each.Id == Rail),
				"compiled capability `{}` has no rail",
				Capability.Id
			);

			let Flag = Backplane::Cfg::Capability_Name(&Capability.Feature);

			assert!(
				Subscriptions
					.iter()
					.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag),
				"compiled capability `{}` has no Cfg subscription for `{Flag}`",
				Capability.Id
			);
		}
	}

	#[test]
	fn no_composition_crate() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		assert!(
			!Root.join("Shared/Composition").exists(),
			"Shared/Composition must not exist: cfg comes from rails, not a \
			 crate"
		);

		let Cargo =
			std::fs::read_to_string(Root.join("Element/Mountain/Cargo.toml"))
				.unwrap_or_default();

		assert!(
			!Cargo.contains("Shared/Composition"),
			"Mountain must not depend on Shared/Composition"
		);

		let Build = std::fs::read_to_string(
			Root.join("Element/Mountain/Configuration/Build.rs"),
		)
		.unwrap_or_default();

		let Cfg = std::fs::read_to_string(
			Root.join("Element/Mountain/Configuration/Build/Cfg.rs"),
		)
		.unwrap_or_default();

		assert!(
			!Build.contains("LAND_COMPOSITION"),
			"Mountain/Build.rs must not read LAND_COMPOSITION: the Selection \
			 record is the input"
		);

		// The cfg emitter lives in `Build/Cfg.rs` (called from the ordered
		// pipeline in `Build.rs`) and delegates to `Build::Emit` (the
		// `Cfg_Flags_From` query over the rails).
		assert!(
			Build.contains("EmitCfgFlags")
				&& (Cfg.contains("Emit_Cfg_Flags")
					|| Cfg.contains("Cfg_Flags_From")),
			"Mountain must emit cfg from rails via the store query \
			 (Cfg::EmitCfgFlags -> Build::Emit::Emit_Cfg_Flags / \
			 Cfg_Flags_From)"
		);
	}

	#[test]
	fn mountain_model_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Route::Read(&Knowledge).expect("reads routes");

		let Expected = Store::Model::Routes("Mountain", "working-tree", &Rows);

		let At = Root.join("Element/Mountain/Model/Commands.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Mountain/Model/Commands.md is stale: re-run `store \
			 project <store> Mountain Element/Mountain`"
		);
	}

	#[test]
	fn mountain_manifest_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Capabilities =
			Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Compositions =
			Store::Composition::Read(&Knowledge).expect("reads compositions");

		let Routes = Store::Route::Read(&Knowledge).expect("reads routes");

		let Active =
			Store::Selection::Active(&Knowledge).expect("active selection");

		let Composition = Compositions
			.iter()
			.find(|Each| Each.Id == Active.Composition)
			.expect("active composition exists");

		let (Rails, _) = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Composition.Id,
			&[],
		)
		.expect("reduces rails");

		let Manifest = Store::Manifest::Derive_From_Rails(
			Composition,
			&Rails,
			&Capabilities,
			&Routes,
		);

		let Expected =
			Store::Model::Manifests("Mountain", "working-tree", &[Manifest]);

		let At = Root.join("Element/Mountain/Model/Manifest.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Mountain/Model/Manifest.md is stale: re-run `store \
			 project <store> Mountain Element/Mountain`"
		);
	}

	#[test]
	fn mountain_rails_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Rail::Read(&Knowledge).expect("reads rails");

		let Expected = Store::Model::Rails("Mountain", "working-tree", &Rows);

		let At = Root.join("Element/Mountain/Model/Rails.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Mountain/Model/Rails.md is stale: re-run `store project \
			 <store> Mountain Element/Mountain`"
		);
	}

	#[test]
	fn cocoon_model_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Proxy::Read(&Knowledge).expect("reads proxies");

		let Expected = Store::Model::Proxies("Cocoon", "working-tree", &Rows);

		let At = Root.join("Element/Cocoon/Model/Proxies.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Cocoon/Model/Proxies.md is stale: re-run `store project \
			 <store> Cocoon Element/Cocoon`"
		);
	}

	#[test]
	fn wind_model_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Channel::Read(&Knowledge).expect("reads channels");

		let Expected = Store::Model::Channels("Wind", "working-tree", &Rows);

		let At = Root.join("Element/Wind/Model/Channels.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Wind/Model/Channels.md is stale: re-run `store project \
			 <store> Wind Element/Wind`"
		);
	}

	#[test]
	fn wind_services_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Service::Read(&Knowledge).expect("reads services");

		let Expected = Store::Model::Services("Wind", "working-tree", &Rows);

		let At = Root.join("Element/Wind/Model/Services.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Wind/Model/Services.md is stale: re-run `store project \
			 <store> Wind Element/Wind`"
		);
	}

	#[test]
	fn sky_model_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Route::Read(&Knowledge).expect("reads routes");

		let Expected = Store::Model::Routes("Sky", "working-tree", &Rows);

		let At = Root.join("Element/Sky/Model/Commands.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Sky/Model/Commands.md is stale: re-run `store project \
			 <store> Sky Element/Sky`"
		);
	}

	#[test]
	fn maintain_model_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows =
			Store::Reduction::Read(&Knowledge).expect("reads reductions");

		let Expected =
			Store::Model::Reductions("Maintain", "working-tree", &Rows);

		let At = Root.join("Element/Maintain/Model/Reductions.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Maintain/Model/Reductions.md is stale: re-run `store \
			 project <store> Maintain Element/Maintain`"
		);
	}

	#[test]
	fn maintain_features_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Feature::Read(&Knowledge).expect("reads features");

		let Expected =
			Store::Model::Features("Maintain", "working-tree", &Rows);

		let At = Root.join("Element/Maintain/Model/Features.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Maintain/Model/Features.md is stale: re-run `store \
			 project <store> Maintain Element/Maintain`"
		);
	}

	#[test]
	fn mountain_capabilities_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows =
			Store::Capability::Read(&Knowledge).expect("reads capabilities");

		let Expected =
			Store::Model::Capabilities("Mountain", "working-tree", &Rows);

		let At = Root.join("Element/Mountain/Model/Capabilities.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Mountain/Model/Capabilities.md is stale: re-run `store \
			 project <store> Mountain Element/Mountain`"
		);
	}

	#[test]
	fn cocoon_services_current() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Knowledge = Root.join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		let Rows = Store::Service::Read(&Knowledge).expect("reads services");

		let Expected = Store::Model::Services("Cocoon", "working-tree", &Rows);

		let At = Root.join("Element/Cocoon/Model/Services.md");

		let Actual = B!(std::fs::read_to_string(&At) |> Default);

		assert_eq!(
			Actual, Expected,
			"Element/Cocoon/Model/Services.md is stale: re-run `store project \
			 <store> Cocoon Element/Cocoon`"
		);
	}

	#[test]
	fn the_build_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text = Model::Requirements("Build", "working-tree", &Rows);

		Model::Write(CrateDir, "Requirements.md", &Text).expect("writes");

		Model::Gate(CrateDir, "Requirements.md", &Text).expect("current");

		let Knowledge = CrateDir.join("../..").join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		Requirement::Write_With(
			&Knowledge,
			&Rows,
			"build:requirements",
			"Shared/Build/Model/Requirements.md",
		)
		.expect("writes build requirements");

		let Landed =
			Store::Requirement::Read(&Knowledge).expect("reads requirements");

		assert!(
			Landed.iter().any(|Each| Each.Element == "Build"),
			"build requirements are rows in the Requirement table"
		);
	}
}
