//! # Hosted::Test::Behavior::Workspace::Excludes_Matches_Workspace_Path_Boundaries: workspace exclude path boundaries
//!
//! ## Contract
//!
//! - `Workspace::Excludes` MUST match an excluded path and every path below it
//!   at a path boundary, fold backslashes, and never match a sibling prefix.

/// `Workspace::Excludes` matches excluded paths at a path boundary only.
#[test]
fn Fn() {
	let Excluded = vec![
		String::from("Element/Water"),
		String::from("Dependency/Development/Dependency/node"),
	];

	assert!(Hosted::Workspace::Excludes(&Excluded, "Element/Water"));

	assert!(Hosted::Workspace::Excludes(&Excluded, "Element/Water/Core"));

	assert!(Hosted::Workspace::Excludes(
		&Excluded,
		"Element\\Water\\Core"
	));

	assert!(!Hosted::Workspace::Excludes(&Excluded, "Element/Waterfall"));

	assert!(!Hosted::Workspace::Excludes(&Excluded, "Element/Air"));
}
