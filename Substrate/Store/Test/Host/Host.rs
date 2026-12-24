//! # LibraryStore::Test::Host: host adapters and their artefact placements
//!
//! ## Contract
//!
//! - `Host::Defaults()` MUST declare five adapters, including disk `Tauri`
//!   (`FrontendDist = "Target/frontend"`: the localhost plugin serves the
//!   embedded asset map), `Tauri-Embed` (`FrontendDist = "Target/frontend"`)
//!   and `Tauri-Server` (a URL `FrontendDist`: the window loads the node
//!   server, so no frontend is embedded).
//! - `HostEntry::Defaults()` MUST give every host at least one entry using mode
//!   `Disk` or `Embed`, and its disk/embedded maps MUST place the pinned
//!   resource keys.
//! - `Host::Write` MUST refuse an empty `Root`, and `HostEntry::Write` MUST
//!   refuse an empty `From` or an unknown `Mode`, naming the field (mechanism:
//!   `Result`).
//! - `Check::Run::Fn` MUST report an empty host and a host entry pointing at an
//!   absent artefact.
//!
//! ## Limits
//!
//! - Counts and placement maps are pinned to the current defaults, so adding an
//!   adapter or placement requires updating this test.
//! - The test inspects declared rows and checks; it does not run Tauri
//!   packaging or copy resources.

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

#[path = "../Support.rs"]
mod Support;

#[path = "Host/hosts_and_entries_round_trip_on_a_scratch_store.rs"]
pub mod hosts_and_entries_round_trip_on_a_scratch_store;

#[path = "Host/a_host_without_a_root_and_a_bad_entry_are_refused.rs"]
pub mod a_host_without_a_root_and_a_bad_entry_are_refused;

#[path = "Host/the_host_checks_name_an_empty_host_and_a_missing_source.rs"]
pub mod the_host_checks_name_an_empty_host_and_a_missing_source;

#[path = "Host/the_host_entries_place_the_tauri_resource_maps_the_build_used_to_hand_copy.rs"]
pub mod the_host_entries_place_the_tauri_resource_maps_the_build_used_to_hand_copy;
