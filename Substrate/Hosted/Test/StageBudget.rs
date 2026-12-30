//! # StageBudget: focused checks for `Hosted::Stage::Budget`
//!
//! ## Contract
//!
//! - `Evaluate_Reports_Relative_Verdicts`: single-value comparisons use
//!   relative basis-point tolerances only; zero baselines are incomparable
//!   unless both sides are zero.
//! - `Evaluate_Samples_Requires_Minimum_And_Uses_Median`: sample comparisons
//!   require the policy sample floor and compare medians.
//! - `Ratio_Basis_Points_Is_Overflow_Safe`: basis-point ratios use a wide
//!   intermediate and refuse zero baselines.
//! - `Verdicts_Use_Canonical_Kebab_Spellings`: every verdict spelling matches
//!   its canonical kebab label.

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

#[test]
fn Evaluate_Reports_Relative_Verdicts() {
	let Policy = Hosted::Stage::Budget::Policy::default();

	assert_eq!(
		Policy.Evaluate(1_000, 1_000).Verdict,
		Hosted::Stage::Budget::Verdict::Within
	);

	assert_eq!(
		Policy.Evaluate(1_000, 1_149).Verdict,
		Hosted::Stage::Budget::Verdict::Within
	);

	assert_eq!(
		Policy.Evaluate(1_000, 1_151).Verdict,
		Hosted::Stage::Budget::Verdict::Regressed
	);

	assert_eq!(
		Policy.Evaluate(1_000, 851).Verdict,
		Hosted::Stage::Budget::Verdict::Improved
	);

	assert_eq!(
		Policy.Evaluate(0, 0).Verdict,
		Hosted::Stage::Budget::Verdict::Within
	);

	assert_eq!(
		Policy.Evaluate(0, 1).Verdict,
		Hosted::Stage::Budget::Verdict::Incomparable
	);

	assert!(Policy.Evaluate(1_000, 1_151).Is_Regression());
}

#[test]
fn Evaluate_Samples_Requires_Minimum_And_Uses_Median() {
	let Policy = Hosted::Stage::Budget::Policy::New(1_000, 1_000, 3);

	assert_eq!(
		Policy.Evaluate_Samples(&[100, 100], &[100, 100, 100]).Verdict,
		Hosted::Stage::Budget::Verdict::Incomparable
	);

	assert_eq!(
		Policy.Evaluate_Samples(&[100, 100, 100], &[109, 110, 111]).Verdict,
		Hosted::Stage::Budget::Verdict::Within
	);

	assert_eq!(
		Policy.Evaluate_Samples(&[100, 100, 100], &[120, 120, 120]).Verdict,
		Hosted::Stage::Budget::Verdict::Regressed
	);

	assert_eq!(Hosted::Stage::Budget::Median(&[4, 1, 3]), Some(3));

	assert_eq!(Hosted::Stage::Budget::Median(&[1, 2, 3, 4]), Some(2));
}

#[test]
fn Ratio_Basis_Points_Is_Overflow_Safe() {
	assert_eq!(
		Hosted::Stage::Budget::Ratio_Basis_Points(100, 125),
		Some(12_500)
	);

	assert_eq!(
		Hosted::Stage::Budget::Ratio_Basis_Points(u64::MAX, u64::MAX),
		Some(10_000)
	);

	assert_eq!(Hosted::Stage::Budget::Ratio_Basis_Points(0, 1), None);
}

#[test]
fn Verdicts_Use_Canonical_Kebab_Spellings() {
	for (Verdict, Expected) in [
		(Hosted::Stage::Budget::Verdict::Improved, "improved"),
		(Hosted::Stage::Budget::Verdict::Within, "within"),
		(Hosted::Stage::Budget::Verdict::Regressed, "regressed"),
		(Hosted::Stage::Budget::Verdict::Incomparable, "incomparable"),
	] {
		assert_eq!(Verdict.As_Str(), Expected);
	}
}
