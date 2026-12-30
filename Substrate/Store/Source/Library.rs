//! # Store: the store's schema and the readiness an Element polls with
//!
//! ## Contract
//!
//! - `Poll` MUST open the store read-only; a write from a poll MUST be refused.
//! - `Claim`/`Need`/`Publish`/`Ask` MUST be the readiness records every Element
//!   agrees on.
//! - The store MUST sit below the Elements; Maintain keeps the verbs (Publish,
//!   Ask, Claim, Tick).
//!
//! ## Limits
//!
//! - An Element asks whether it can run; it does not own the write path.
//! - Generic table mechanics are owned by `Tabular`; Store owns the concrete
//!   family composition.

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

#[macro_use]
pub mod Template;

#[macro_use]
pub mod Foundation;

pub mod Build;

pub mod Cache;

pub mod Contract;

pub mod Derived;

pub mod Flow;

pub mod Interface;

pub mod Inventory;

pub mod Knowledge;

pub mod Lifecycle;

pub mod Projection;

pub mod Runtime;

pub mod Shard;

pub mod Upstream;

pub mod Workflow;

#[cfg(test)]
mod URIValue_Test;
