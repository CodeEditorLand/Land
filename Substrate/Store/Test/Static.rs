//! # LibraryStore::Test::Static: lifecycle machines, tree grouping and the chain from facts to declarations
//!
//! ## Contract
//!
//! - `Port::Lifecycle` MUST walk the declared hooks for `Procedure/Assembly`,
//!   `Procedure/Infer`, `Procedure/Substitute` and `Procedure/Export`, loop
//!   from `settle` to the first hook, reach `Retired` on `retire`, and use only
//!   declared hooks as events.
//! - `Tree::Of` MUST accept valid `vs/...` module paths and MUST return `None`
//!   for empty, too-short or trailing-slash paths.
//! - Every `Family::All` descriptor MUST have non-empty name/title/field, a
//!   `_Consistent` check, a unique name and working count/id readers.
//! - `Turn::Record` MUST append turns with increasing sequence and
//!   `Turn::Export` MUST emit one JSONL line per turn; `Session::Finish` MUST
//!   update the session row in place.
//! - `Candidate::Admit` MUST require a tool, input digest and output;
//!   `Adapter::Validate` MUST refuse absolute/home roots and empty phases;
//!   `Composition::Provides_Capability` MUST refuse an unknown root and accept
//!   an empty capability id.
//! - `Tree::Derive` MUST group module services into trees and fold contribution
//!   prefixes; `Rail::Reduce` plus `Manifest::Derive_From_Rails` MUST include
//!   capabilities reachable through roots and forbid the rest.
//!
//! ## Limits
//!
//! - Exercises defaults and scratch fixtures; no external tool is invoked and
//!   counts are tied to the default rows.
//! - The chain test asserts `Headless` inclusion/forbiddance and Cfg
//!   subscriptions for compiled capabilities only.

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

mod Support;

#[path = "Static/the_lifecycle_walks_the_assembly_hooks.rs"]
pub mod the_lifecycle_walks_the_assembly_hooks;

#[path = "Static/the_infer_port_declares_its_hooks_and_chains_its_lifecycle.rs"]
pub mod the_infer_port_declares_its_hooks_and_chains_its_lifecycle;

#[path = "Static/the_substitute_port_declares_its_hooks_and_chains_its_lifecycle.rs"]
pub mod the_substitute_port_declares_its_hooks_and_chains_its_lifecycle;

#[path = "Static/the_tree_path_parser_refuses_odd_modules.rs"]
pub mod the_tree_path_parser_refuses_odd_modules;

#[path = "Static/every_family_descriptor_is_well_formed.rs"]
pub mod every_family_descriptor_is_well_formed;

#[path = "Static/family_rows_use_the_typed_binary_codec.rs"]
pub mod family_rows_use_the_typed_binary_codec;

#[path = "Static/the_turns_append_and_export.rs"]
pub mod the_turns_append_and_export;

#[path = "Static/admission_requires_provenance.rs"]
pub mod admission_requires_provenance;

#[path = "Static/the_adapter_refuses_machine_paths.rs"]
pub mod the_adapter_refuses_machine_paths;

#[path = "Static/the_port_emits_tokens.rs"]
pub mod the_port_emits_tokens;

#[path = "Static/the_closure_refuses_unknown_roots.rs"]
pub mod the_closure_refuses_unknown_roots;

#[path = "Static/the_tree_groups_modules_and_folds_contributions.rs"]
pub mod the_tree_groups_modules_and_folds_contributions;

#[path = "Static/the_lifecycle_survives_odd_ports.rs"]
pub mod the_lifecycle_survives_odd_ports;

#[path = "Static/the_chain_declares_from_the_facts.rs"]
pub mod the_chain_declares_from_the_facts;
