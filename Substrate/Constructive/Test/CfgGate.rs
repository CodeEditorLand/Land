//! # Constructive::Test::CfgGate: the capability cfg surface has one owner
//!
//! ## Contract
//!
//! - Product source MUST NOT contain a raw `#[cfg(...land_cap_...)]` attribute
//!   site; any such site fails `no_raw_land_cap_cfg_attributes` (mechanism:
//!   `assert!` over the collected list).
//! - The `land_cap_` literal MUST NOT appear in code outside
//!   `Substrate/Compositional` and `Substrate/Rail`;
//!   `no_land_cap_string_literals_outside_owner_crates` MUST fail otherwise
//!   (mechanism: `assert!`).
//! - `Substrate/Store/Source/Contract/Capability/Defaults_Decl.rs` MUST declare
//!   `Window`, `CommandRelay` and `DocumentService`.
//! - Every `#[Rail::when("Capability/<Name>")]` and
//!   `#[Rail::unless("Capability/<Name>")]` MUST name a declared capability,
//!   and `Capability_Flag(<Name>)` MUST equal `Capability_Name(<Feature>)` for
//!   that declaration (mechanism: `assert!`).
//! - The file walker MUST skip `Target`, `Documentation`, `Dependency`,
//!   `node_modules`, `.git`, `Generated`, every `Test/` directory and every
//!   `Test*.rs` file, and MUST ignore `//` comments.
//!
//! ## Limits
//!
//! - Parsing is line-based and heuristic: it strips `//` comments but not block
//!   comments, and matches `#[cfg` up to the next `]`.
//! - Only the three authored capability declarations are required; the gate
//!   does not verify other capability rows beyond those names.
//! - It depends on the surrounding Land tree being present under
//!   `CARGO_MANIFEST_DIR`.
//!
//! Because: capability gates must stay a closed set derived from authored
//! capability rows instead of hand-spelled cfg strings.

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

//! Schema index: declares the test leaves under `CfgGate/`; each leaf owns one
//! test.

#[path = "CfgGate/no_raw_land_cap_cfg_attributes.rs"]
pub mod no_raw_land_cap_cfg_attributes;

#[path = "CfgGate/no_land_cap_string_literals_outside_owner_crates.rs"]
pub mod no_land_cap_string_literals_outside_owner_crates;

#[path = "CfgGate/land_rail_capabilities_match_declarations.rs"]
pub mod land_rail_capabilities_match_declarations;

#[path = "CfgGate/Support.rs"]
pub mod Support;

#[path = "CfgGate/absent_store_emits_defaults_without_missing_watch.rs"]
pub mod absent_store_emits_defaults_without_missing_watch;
