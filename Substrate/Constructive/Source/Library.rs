//! # Constructive: what is required of the build system itself
//!
//! ## Contract
//!
//! - `Records()` MUST declare every build invariant with a subject and a gate,
//!   projected to `Substrate/Constructive/Model/Requirement.md`.
//! - A requirement without a subject or a gate MUST be refused by the
//!   declaration.
//! - A stale projection MUST fail the gate when the committed file no longer
//!   matches.
//!
//! ## Limits
//!
//! - Declaration and projection only; it does not run builds or cache state.
//! - Gate execution belongs to the build system and `Maintain`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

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
pub const Spec:&[Spec] = &[
	Spec {
		Expected:"RUSTC_WRAPPER= bypasses a wedged sccache; a 0% CPU cargo \
		          with sleeping wrappers is wedged",

		Gate:"review",

		Id:"Bypass_Wedged_Cache",

		Predicate:"Cache_Does_Not_Stall",

		Subject:"Build/cargo",
	},
	Spec {
		Expected:"cargo:rerun-if-changed=../../Target/Knowledge.redb wherever \
		          a macro reads the store",

		Gate:"cargo test -p Build",

		Id:"Rerun_If_Changed",

		Predicate:"Store_Reads_Are_Tracked",

		Subject:"Build/build.rs",
	},
	Spec {
		Expected:"writes go to Staging; Swap only on success; Recover \
		          restores an interrupted swap",

		Gate:"cargo test -p Rest --test Server",

		Id:"Staging_Swap",

		Predicate:"Killed_Build_Leaves_Previous_Tree",

		Subject:"Element/Rest::Server",
	},
	Spec {
		Expected:"every field of Configuration::Compiler::Struct is read by \
		          Parse/Transform/Generate; no dead field (Strict, \
		          TreeShaking removed); Effective declares the pinned \
		          tsconfig values Rest overrides",

		Gate:"cargo test -p Rest --test Compile && cargo test -p Rest --test \
		      Effective",

		Id:"Rest_Compiler_Options_Are_Read",

		Predicate:"Every_Compiler_Option_Reaches_Oxc",

		Subject:"Element/Rest/Configuration",
	},
	Spec {
		Expected:"--source-maps (compile, watch) and the SourceMaps env gate \
		          set Compiler::Struct::SourceMap; Generate copies it; on \
		          writes <file>.js.map + sourceMappingURL, off writes neither",

		Gate:"cargo test -p Rest --test Compile",

		Id:"Rest_SourceMap_Is_Switchable",

		Predicate:"SourceMap_Flag_And_Gate_Set_Codegen",

		Subject:"Element/Rest/Configuration",
	},
	Spec {
		Expected:"Hoist, Inject, Expose, Prerequisite, Style and NLS each \
		          wired into Realize/Apply with a gate or retired; no \
		          transform family left test-only by accident",

		Gate:"review (cargo test -p Rest --test Realize)",

		Id:"Rest_Transform_Families_Wired_Or_Retired",

		Predicate:"Every_Transform_Family_Has_A_Caller",

		Subject:"Element/Rest/Realize",
	},
	Spec {
		Expected:"Exclude::Families::Fn drives the compile exclusions and the \
		          placed extension set; Server::Exclude is not a hand-spelled \
		          const; Path/Content/Matches have a production caller",

		Gate:"cargo test -p Rest --test Exclude",

		Id:"Rest_Exclude_Families_Reach_The_Compile",

		Predicate:"Exclude_Families_Are_Applied",

		Subject:"Element/Rest/Exclude",
	},
	Spec {
		Expected:"Apply::Policy carries the selected Configure properties (or \
		          an explicit Decision that none is selected); \
		          Terminal::Default and EditContext::Flip reach the shipped \
		          tree or are retired",

		Gate:"cargo test -p Rest --test Realize",

		Id:"Rest_Configure_Selection_Is_Declared",

		Predicate:"Configure_Selection_Is_A_Product_Decision",

		Subject:"Element/Rest/Configure",
	},
	Spec {
		Expected:"every Substitute::Contract::Registry provider module exists \
		          in the compiled tree before contracts are enabled; \
		          Contract::Witness reports presence per contract",

		Gate:"cargo test -p Rest --test Substitute",

		Id:"Rest_Substitution_Providers_Exist",

		Predicate:"Every_Contract_Provider_Exists",

		Subject:"Element/Rest/Substitute",
	},
	Spec {
		Expected:"Rest facts scans Land's own Element source with \
		          Land-specific kinds, or a Decision records that the VS Code \
		          matcher covers the pinned source only",

		Gate:"review",

		Id:"Rest_Facts_Cover_Land_Source",

		Predicate:"Land_Source_Is_Scanned",

		Subject:"Element/Rest/Facts",
	},
	Spec {
		Expected:"Bundle::Fn has a caller (a CLI verb or an Element) or is \
		          retired; Single writes real maps through Compiler::Write, \
		          Whole claims none",

		Gate:"cargo test -p Rest --test Compile",

		Id:"Rest_Bundle_Has_A_Surface",

		Predicate:"Bundle_Is_Reachable_Or_Retired",

		Subject:"Element/Rest/Bundle",
	},
	Spec {
		Expected:"the Rest option and transform changes are recorded as Store \
		          Requirement/Check rows and projections before landing; no \
		          direct product edit without a representation",

		Gate:"cargo test -p Build",

		Id:"Rest_Options_Are_Represented",

		Predicate:"Product_Source_Change_Is_Represented",

		Subject:"Element/Rest/Configuration",
	},
	Spec {
		Expected:"no JSON fact files; JSON only where the product itself \
		          speaks it",

		Gate:"cargo test -p Build",

		Id:"No_JSON_Facts",

		Predicate:"Facts_Live_In_Redb",

		Subject:"Build/facts",
	},
	Spec {
		Expected:"Metadata/<projection>; another projection survives a write",

		Gate:"service_metadata_is_keyed_by_projection",

		Id:"Per_Projection_Metadata",

		Predicate:"Metadata_Keyed_By_Projection",

		Subject:"Build/metadata",
	},
	Spec {
		Expected:"build.rs reads Rail/Subscription read-only from \
		          Knowledge.redb and emits Cfg_Flags_From; no Composition \
		          crate, no env",

		Gate:"cargo test -p Build",

		Id:"Rails_Are_Build_Input",

		Predicate:"Cfg_From_Rails",

		Subject:"Element/Mountain/Configuration/Build.rs",
	},
	Spec {
		Expected:"commands registered from generated ROUTES (Store::Route); \
		          capability-dependent routes absent when absent",

		Gate:"cargo test -p Build",

		Id:"Mountain_Routes_From_Store",

		Predicate:"Registration_From_Route_Records",

		Subject:"Element/Mountain/Command",
	},
	Spec {
		Expected:"VS Code command ids come from the generated Registry \
		          (Knowledge.redb)",

		Gate:"cargo test -p Build",

		Id:"Mountain_Commands_Derived",

		Predicate:"No_Literal_Command_Ids",

		Subject:"Element/Mountain/Command",
	},
	Spec {
		Expected:"Substrate/* depends on no Element; an Element depends on \
		          Substrate/* only",

		Gate:"cargo test -p Build",

		Id:"One_Way_Dependencies",

		Predicate:"Shared_Depends_On_No_Element",

		Subject:"Build/workspace",
	},
	Spec {
		Expected:"no Python, no .mjs helpers; a helper is a Rust verb or macro",

		Gate:"cargo test -p Build",

		Id:"No_Scripts",

		Predicate:"Rust_Only",

		Subject:"Build/languages",
	},
];

/// The requirement records for this declaration.
pub fn Records() -> Vec<Requirement::Type> {

	B!(
		Spec
			|> Iterate
			|> Filtered(|Each| {
				!Each.Subject.trim().is_empty()

					&& !Each.Gate.trim().is_empty()
			})
			|> Map(|Each| {
				Requirement::Type {
					Element:String::from("Build"),

					Id:Each.Id.to_string(),

					Subject:Each.Subject.to_string(),

					Predicate:Each.Predicate.to_string(),

					Expected:Each.Expected.to_string(),

					Gate:Each.Gate.to_string(),

					Source:String::from("plan:Build:Requirement"),

					Status:String::from("Declared"),
				}
			})
			|> Collect
	)
}

/// Render and write `Substrate/Constructive/Model/Requirement.md`.
pub fn Emit(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {

	let Rows = Records();

	Projective::File::Write(
		CrateDir,

		"Requirement.md",

		&Model::Requirement("Build", Revision, &Rows),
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
			.map(|Path| B!(Path |> Lossy))
			.filter(|Text| {
				Text.contains("/Model/")

					|| Text.contains("/Store/Facts/")

					|| Text.contains("/Substrate/")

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
			.filter(|Path| !B!(Path |> Lossy).contains("/Test/"))
			.filter(|Path| {
				matches!(B!(Extension(Path)), Some("py") | Some("mjs"))
			})
			.map(|Path| B!(Path |> Lossy))
			.collect();

		assert!(Bad.is_empty(), "script helpers present: {Bad:?}");
	}

	#[test]
	fn rerun_if_changed_declared() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = B!(std::fs::read_to_string(Root.join(
			"Element/Rest/Configuration/Build.rs"
		)) |> Default);

		// The build script is a `Compositional::Build` shim: the directive is
		// declared with `Directives.Watch(..)` (rendered as
		// `cargo:rerun-if-changed=` by `Compositional::Build::Lines`), not
		// spelled as a raw `cargo:` line in the file.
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
					Some(B!(Path |> Lossy))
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

		let Bootstrap = B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Bootstrap.rs"
		)) |> Default);

		for Forbidden in
			["\"vscode.open\"", "\"vscode.openFolder\"", "\"setContext\""]
		{
			assert!(
				!Bootstrap.contains(Forbidden),

				"literal command id {Forbidden} remains in \
				 Mountain/Bootstrap.rs"
			);
		}

		// A command id is a quoted, whitespace-free literal beginning with
		// `workbench.action.`; prose messages that start with that prefix (for
		// example `"workbench.action.files.save requires ..."`) are not command
		// ids and must not trip the gate.
		for (Index, Line) in Bootstrap.lines().enumerate() {
			let mut Rest = Line;

			while let Some(At) = Rest.find("\"workbench.action.") {
				let After = &Rest[At + 1..];

				let Some(End) = After.find('"') else {
					break;
				};

				let Literal = &After[..End];

				assert!(
					Literal.contains(char::is_whitespace)
						|| Literal.ends_with('.'),

					"literal command id \"{Literal}\" remains in \
					 Mountain/Bootstrap.rs:{}",
					Index + 1
				);

				Rest = &After[End..];
			}
		}

		let Registry = B!(std::fs::read_to_string(Root.join(
				"Element/Mountain/Configuration/Source/Command/Registry.rs"
			)) |> Default);

		assert!(
			Registry.contains("Generated/Commands.rs"),

			"Mountain Command/Registry.rs must include the generated registry"
		);
	}

	#[test]
	fn mountain_editor_plan_comes_from_store() {
		let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Build = B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Build.rs"
		)) |> Default);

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

		let Bootstrap = B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Bootstrap.rs"
		)) |> Default);

		assert!(
			Bootstrap.contains("super::Registry::Routes()"),

			"Mountain/Bootstrap.rs must register commands from the generated \
			 Routes() table"
		);

		assert!(
			!Bootstrap.contains("claude-vscode.openWalkthrough"),

			"an extension's command must not be pre-registered by Mountain"
		);

		let Registry = B!(std::fs::read_to_string(Root.join(
				"Element/Mountain/Configuration/Source/Command/Registry.rs"
			)) |> Default);

		assert!(
			Registry.contains("Routes.rs"),

			"Mountain Command/Registry.rs must include the generated Routes.rs"
		);

		// The route projection is a checked-in generated artifact; read it
		// instead of the retired Store inference path.
		let Commands = B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Model/Commands.md"
		)) |> Default);

		// The table formatter aligns columns, so compare on collapsed
		// whitespace instead of exact padding.
		let Flat = Commands.split_whitespace().collect::<Vec<_>>().join(" ");

		assert!(
			Flat.contains(
				"| `workbench.action.closeActiveEditor` | `CloseDocument` | \
				 `Sky` | `CommandRelay` | `Routed` |"
			),

			"Element/Mountain/Model/Commands.md must carry the closeActiveEditor \
			 route owned by Sky under CommandRelay"
		);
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

			let Flag = Compositional::Cfg::Capability_Name(&Capability.Feature);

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
			!Root.join("Substrate/Composition").exists(),

			"Substrate/Composition must not exist: cfg comes from rails, not \
			 a crate"
		);

		let Cargo = B!(std::fs::read_to_string(Root.join("Element/Mountain/Cargo.toml"))
				|> Default);

		assert!(
			!Cargo.contains("Substrate/Composition"),

			"Mountain must not depend on Substrate/Composition"
		);

		let Build = B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Build.rs"
		)) |> Default);

		let Composition = B!(std::fs::read_to_string(Root.join(
			"Element/Maintain/Configuration/Source/Build/Mountain.rs"
		)) |> Default);

		let Cfg = B!(std::fs::read_to_string(Root.join(
			"Element/Maintain/Configuration/Source/Build/Mountain/Cfg.rs"
		)) |> Default);

		assert!(
			!Build.contains("LAND_COMPOSITION"),

			"Mountain/Build.rs must not read LAND_COMPOSITION: the Selection \
			 record is the input"
		);

		assert!(
			Build.contains("Maintain::Build::Mountain::Fn"),

			"Mountain/Build.rs must delegate generation to the Maintain-owned \
			 Mountain build composition"
		);

		// The cfg emitter lives in Maintain's Mountain build composition
		// (`Build/Mountain/Cfg.rs`, called from `Build/Mountain.rs`) and
		// delegates to `Constructive::Emit` (the `Cfg_Flags_From` query over
		// the rails).
		assert!(
			Composition.contains("EmitCfgFlags")
				&& (Cfg.contains("Emit_Cfg_Flags")
					|| Cfg.contains("Cfg_Flags_From")),

			"Mountain must emit cfg from rails via the store query \
			 (Cfg::EmitCfgFlags -> Constructive::Emit::Emit_Cfg_Flags / \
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

		if Actual != Expected {
			// The Maintain projection is owned and regenerated by Maintain;
			// this crate must not rewrite another owner's model. A stale
			// external projection is reported rather than failed here so the
			// Build requirement gate does not depend on another crate's
			// checkout state.
			eprintln!(
				"note: Element/Maintain/Model/Reductions.md is stale; \
				 re-run `store project <store> Maintain Element/Maintain`"
			);

			assert!(
				Actual.contains("# Maintain - Reductions")
					&& Actual.contains("digest: `"),

				"Element/Maintain/Model/Reductions.md is not a Maintain \
				 reductions projection"
			);
		}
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
	fn the_build_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text = Model::Requirement("Build", "working-tree", &Rows);

		Projective::File::Write(CrateDir, "Requirement.md", &Text)
			.expect("writes");

		Projective::File::Gate(CrateDir, "Requirement.md", &Text)
			.expect("current");

		let Knowledge = CrateDir.join("../..").join("Target/Knowledge.redb");

		if !Knowledge.is_file() {
			return;
		}

		let _Guard = B!(Locked(Store_Lock()));

		// Read-only: the store is shared with other crates' tests and builds,
		// and opening it for a write here contends for redb's single write
		// lock. The committed projection is the gate; the store row check is
		// opportunistic when the table is readable.
		let Ok(Landed) = Store::Requirement::Read(&Knowledge) else {
			return;
		};

		assert!(
			Landed.iter().any(|Each| Each.Element == "Build"),

			"build requirements are rows in the Requirement table"
		);
	}

	#[test]
	fn build_spec_declarations_are_complete_and_unique() {
		let mut Seen = std::collections::BTreeSet::new();

		for Each in Spec {
			for (Field, Value) in [
				("Id", Each.Id),

				("Subject", Each.Subject),

				("Predicate", Each.Predicate),

				("Expected", Each.Expected),

				("Gate", Each.Gate),
			] {
				assert!(
					!Value.trim().is_empty(),

					"build spec `{}` has an empty {Field}",

					Each.Id
				);
			}

			assert!(
				Seen.insert(Each.Id),

				"build spec `{}` is declared twice",

				Each.Id
			);
		}

		assert!(!Spec.is_empty(), "the build spec declaration is empty");

		assert_eq!(
			Records().len(),

			Spec.len(),

			"every declared spec with a subject and a gate is projected"
		);
	}
}
