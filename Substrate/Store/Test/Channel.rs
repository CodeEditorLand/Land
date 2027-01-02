//! # LibraryStore::Test::Channel: test fixtures pinning the channel reach derivation
//!
//! The channel reach derivation: which service a channel's handler names.
//!
//! ## Contract
//!
//! - `Channel::Reach(Channels, Services)` MUST pair a channel whose handler
//!   names a service with that row, and an unnamed channel with every service
//!   whose id (6+ chars) appears in the handler target.
//!
//! ## Limits
//!
//! - Test fixture only; no production logic.
//! - Pins the reach derivation.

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

#[path = "Channel/reach_pairs_named_and_target_named_channels_with_services.rs"]
pub mod reach_pairs_named_and_target_named_channels_with_services;
