//! # LibraryStore::Test::S2Reflow: cover computation, stale detection, resealing and batch reflow
//!
//! ## Contract
//!
//! - `Spatial::Cell::Cover(<Cells>)` MUST sort and deduplicate valid 16-hex
//!   cells and MUST ignore invalid ones.
//! - `S2::Reflow::Stale_Sequences`, `Stale_Flows` MUST name rows whose `Region`
//!   disagrees with the cover of their `Path`.
//! - `S2::Reflow::Sequence`, `Flow` and `Shape` MUST recompute `Region` from
//!   `Path`, reseal `Digest`, and produce a row accepted by the family's
//!   `Validate`.
//! - `S2::Reflow::All(<Sequences>, <Flows>, <Shapes>)` MUST count only changed
//!   rows and MUST return unchanged rows intact.
//! - Refuses validation of a reflowed row that still disagrees (mechanism:
//!   `Result` from the family `Validate`).
//!
//! ## Limits
//!
//! - Only default rows with an empty `Region` and one `Root>Child` path are
//!   exercised; deeper trees and malformed paths are not covered.
//! - Digest values are checked for change, not pinned to a specific digest.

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

use std::path::Path;

use LibraryStore::S2;

const Root:&str = "1000000000000000";

const Child:&str = "0c00000000000000";

#[test]
fn Cover_Sorts_And_Dedups_Valid_Cells() {
	let Cover = Spatial::Cell::Cover(&[
		String::from(Root),
		String::from(Child),
		String::from(Root),
		String::from("zz"),
	]);

	assert_eq!(Cover, "0c00000000000000,1000000000000000");
}

#[test]
fn A_Stale_Sequence_Is_Reflowed_And_Resealed() {

	let mut Each = S2::Sequence::Defaults().remove(0);

	Each.Path = format!("{Root}>{Child}");

	Each.Region = String::new();

	let Before = S2::Reflow::Stale_Sequences(&[Each.clone()]);

	assert_eq!(Before, vec![String::from("S2Sequence/Boot.Advance")]);

	let Out = S2::Reflow::Sequence(&Each);

	assert_eq!(Out.Region, "0c00000000000000,1000000000000000");

	assert_ne!(Out.Digest, Each.Digest);

	assert!(
		S2::Sequence::Validate(Path::new(""), &Out).is_ok(),

		"the reflowed row validates"
	);

	assert!(S2::Reflow::Stale_Sequences(&[Out]).is_empty());
}

#[test]
fn Flows_And_Shapes_Reflow_The_Same_Way() {

	let mut Flow = S2::Flow::Defaults().remove(0);

	Flow.Path = format!("{Root}>{Child}");

	Flow.Region = String::new();

	assert_eq!(S2::Reflow::Stale_Flows(&[Flow.clone()]).len(), 1);

	let Flow = S2::Reflow::Flow(&Flow);

	assert_eq!(Flow.Region, "0c00000000000000,1000000000000000");

	assert!(S2::Flow::Validate(Path::new(""), &Flow).is_ok());

	let mut Shape = S2::Shape::Defaults().remove(0);

	Shape.Path = format!("{Root}>{Child}");

	Shape.Region = String::new();

	let Shape = S2::Reflow::Shape(&Shape);

	assert_eq!(Shape.Region, "0c00000000000000,1000000000000000");

	assert!(S2::Shape::Validate(Path::new(""), &Shape).is_ok());
}

#[test]
fn Batch_Reflow_Counts_Only_Changed_Rows() {

	let Clean = S2::Sequence::Defaults();

	let mut Dirty = S2::Flow::Defaults().remove(0);

	Dirty.Region = String::new();

	let Outcome = S2::Reflow::All(&Clean, &[Dirty], &S2::Shape::Defaults());

	assert_eq!(Outcome.Changed, 1);

	assert_eq!(Outcome.Sequences, Clean);

	assert_eq!(Outcome.Flows[0].Region, "1000000000000000");

	assert_eq!(Outcome.Shapes, S2::Shape::Defaults());
}
