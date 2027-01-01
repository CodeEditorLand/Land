//! # Constructive::Requirement::Declaration::Table::Spec: the requirement declaration table
//!
//! ## Contract
//!
//! - `Const` is the build system's requirements, each gated by a real test or
//!   check.

/// The build system's requirements, each gated by a real test or check.
pub const Const: &[Spec] = &[
	Spec {
		Expected: "RUSTC_WRAPPER= bypasses a wedged sccache; a 0% CPU cargo \
		          with sleeping wrappers is wedged",

		Gate: "review",

		ID: "Bypass_Wedged_Cache",

		Predicate: "Cache_Does_Not_Stall",

		Subject: "Build/cargo",
	},
	Spec {
		Expected: "cargo:rerun-if-changed=../../Target/Knowledge.redb wherever \
		          a macro reads the store",

		Gate: "cargo test -p Build",

		ID: "Rerun_If_Changed",

		Predicate: "Store_Reads_Are_Tracked",

		Subject: "Build/build.rs",
	},
	Spec {
		Expected: "writes go to Staging; Swap only on success; Recover \
		          restores an interrupted swap",

		Gate: "cargo test -p Rest --test Server",

		ID: "Staging_Swap",

		Predicate: "Killed_Build_Leaves_Previous_Tree",

		Subject: "Element/Rest::Server",
	},
	Spec {
		Expected: "every field of Configuration::Compiler::Struct is read by \
		          Parse/Transform/Generate; no dead field (Strict, \
		          TreeShaking removed); Effective declares the pinned \
		          tsconfig values Rest overrides",

		Gate: "cargo test -p Rest --test Compile && cargo test -p Rest --test \
		      Effective",

		ID: "Rest_Compiler_Options_Are_Read",

		Predicate: "Every_Compiler_Option_Reaches_Oxc",

		Subject: "Element/Rest/Configuration",
	},
	Spec {
		Expected: "--source-maps (compile, watch) and the SourceMaps env gate \
		          set Compiler::Struct::SourceMap; Generate copies it; on \
		          writes <file>.js.map + sourceMappingURL, off writes neither",

		Gate: "cargo test -p Rest --test Compile",

		ID: "Rest_SourceMap_Is_Switchable",

		Predicate: "SourceMap_Flag_And_Gate_Set_Codegen",

		Subject: "Element/Rest/Configuration",
	},
	Spec {
		Expected: "Hoist, Inject, Expose, Prerequisite, Style and NLS each \
		          wired into Realize/Apply with a gate or retired; no \
		          transform family left test-only by accident",

		Gate: "review (cargo test -p Rest --test Realize)",

		ID: "Rest_Transform_Families_Wired_Or_Retired",

		Predicate: "Every_Transform_Family_Has_A_Caller",

		Subject: "Element/Rest/Realize",
	},
	Spec {
		Expected: "Exclude::Families::Fn drives the compile exclusions and the \
		          placed extension set; Server::Exclude is not a hand-spelled \
		          const; Path/Content/Matches have a production caller",

		Gate: "cargo test -p Rest --test Exclude",

		ID: "Rest_Exclude_Families_Reach_The_Compile",

		Predicate: "Exclude_Families_Are_Applied",

		Subject: "Element/Rest/Exclude",
	},
	Spec {
		Expected: "Apply::Policy carries the selected Configure properties (or \
		          an explicit Decision that none is selected); \
		          Terminal::Default and EditContext::Flip reach the shipped \
		          tree or are retired",

		Gate: "cargo test -p Rest --test Realize",

		ID: "Rest_Configure_Selection_Is_Declared",

		Predicate: "Configure_Selection_Is_A_Product_Decision",

		Subject: "Element/Rest/Configure",
	},
	Spec {
		Expected: "every Substitute::Contract::Registry provider module exists \
		          in the compiled tree before contracts are enabled; \
		          Contract::Witness reports presence per contract",

		Gate: "cargo test -p Rest --test Substitute",

		ID: "Rest_Substitution_Providers_Exist",

		Predicate: "Every_Contract_Provider_Exists",

		Subject: "Element/Rest/Substitute",
	},
	Spec {
		Expected: "Rest facts scans Land's own Element source with \
		          Land-specific kinds, or a Decision records that the VS Code \
		          matcher covers the pinned source only",

		Gate: "review",

		ID: "Rest_Facts_Cover_Land_Source",

		Predicate: "Land_Source_Is_Scanned",

		Subject: "Element/Rest/Facts",
	},
	Spec {
		Expected: "Bundle::Fn has a caller (a CLI verb or an Element) or is \
		          retired; Single writes real maps through Compiler::Write, \
		          Whole claims none",

		Gate: "cargo test -p Rest --test Compile",

		ID: "Rest_Bundle_Has_A_Surface",

		Predicate: "Bundle_Is_Reachable_Or_Retired",

		Subject: "Element/Rest/Bundle",
	},
	Spec {
		Expected: "the Rest option and transform changes are recorded as Store \
		          Requirement/Check rows and projections before landing; no \
		          direct product edit without a representation",

		Gate: "cargo test -p Build",

		ID: "Rest_Options_Are_Represented",

		Predicate: "Product_Source_Change_Is_Represented",

		Subject: "Element/Rest/Configuration",
	},
	Spec {
		Expected: "no JSON fact files; JSON only where the product itself \
		          speaks it",

		Gate: "cargo test -p Build",

		ID: "No_JSON_Facts",

		Predicate: "Facts_Live_In_Redb",

		Subject: "Build/facts",
	},
	Spec {
		Expected: "Metadata/<projection>; another projection survives a write",

		Gate: "service_metadata_is_keyed_by_projection",

		ID: "Per_Projection_Metadata",

		Predicate: "Metadata_Keyed_By_Projection",

		Subject: "Build/metadata",
	},
	Spec {
		Expected: "build.rs reads Rail/Subscription read-only from \
		          Knowledge.redb and emits Cfg_Flags_From; no Composition \
		          crate, no env",

		Gate: "cargo test -p Build",

		ID: "Rails_Are_Build_Input",

		Predicate: "Cfg_From_Rails",

		Subject: "Element/Mountain/Configuration/Build.rs",
	},
	Spec {
		Expected: "commands registered from generated ROUTES (Store::Route); \
		          capability-dependent routes absent when absent",

		Gate: "cargo test -p Build",

		ID: "Mountain_Routes_From_Store",

		Predicate: "Registration_From_Route_Records",

		Subject: "Element/Mountain/Command",
	},
	Spec {
		Expected: "VS Code command ids come from the generated Registry \
		          (Knowledge.redb)",

		Gate: "cargo test -p Build",

		ID: "Mountain_Commands_Derived",

		Predicate: "No_Literal_Command_IDs",

		Subject: "Element/Mountain/Command",
	},
	Spec {
		Expected: "Substrate/* depends on no Element; an Element depends on \
		          Substrate/* only",

		Gate: "cargo test -p Build",

		ID: "One_Way_Dependencies",

		Predicate: "Shared_Depends_On_No_Element",

		Subject: "Build/workspace",
	},
	Spec {
		Expected: "no Python, no .mjs helpers; a helper is a Rust verb or macro",

		Gate: "cargo test -p Build",

		ID: "No_Scripts",

		Predicate: "Rust_Only",

		Subject: "Build/languages",
	},
];

use super::super::Spec::DeclarationSpec as Spec;
