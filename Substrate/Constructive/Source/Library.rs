//! # Constructive: what is required of the build system itself
//!
//! ## Contract
//!
//! - `Requirement::Declaration::Records::Fn()` MUST declare every build
//!   invariant with a subject and a gate, projected to
//!   `Substrate/Constructive/Model/Requirement.md`.
//! - A requirement without a subject or a gate MUST be refused by the
//!   declaration (`Declaration::Validate::Fn`, run by `Emit::Fn`).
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

pub mod Carrier;

#[macro_use]
pub mod Template;

pub mod Requirement;

#[macro_use]
pub mod Registry;

pub mod Emit;
