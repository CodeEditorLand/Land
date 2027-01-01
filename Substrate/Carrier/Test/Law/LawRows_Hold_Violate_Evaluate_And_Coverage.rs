//! # Carrier::Test::Law::LawRows_Hold_Violate_Evaluate_And_Coverage: law row evaluation contract
//!
//! ## Contract
//!
//! - Hold_Law/Violate_Law build one typed LawRow with NoticeID Law:<code> and
//!   Body {Law, Holds, Witness}; Validate accepts it.
//! - Evaluate_Law returns the holding row or a typed LawViolation; LawViolation
//!   exposes code/statement and a non-empty Display.
//! - Evaluate_Law_Rows reports every violated row and nothing for holding rows.
//! - Law_Coverage counts distinct held laws over the closed law set and is
//!   monotone over added held laws; empty rows yield zero coverage.

use Carrier::{
	Evaluate_Law,
	Evaluate_Law_Rows,
	Hold_Law,
	Law_Coverage,
	LawKind,
	Violate_Law,
};

#[test]
fn Hold_Violate_Evaluate_Law_Rows_And_Measure_Coverage() {
	let Held = Hold_Law(LawKind::Enum::GraphAcyclicContainment, "witness");

	assert_eq!(Held.NoticeID, "Law:L4");

	assert_eq!(Held.Body.Law, LawKind::Enum::GraphAcyclicContainment);

	assert!(Held.Body.Holds);

	assert_eq!(Held.Body.Witness, "witness");

	assert!(Held.Validate().is_ok());

	let Violated = Violate_Law(LawKind::Enum::GraphAcyclicContainment, "cycle");

	assert_eq!(Violated.NoticeID, "Law:L4");

	assert!(!Violated.Body.Holds);

	assert_eq!(Violated.Body.Witness, "cycle");

	assert!(
		Evaluate_Law(LawKind::Enum::GraphAcyclicContainment, true, "ok")
			.is_ok()
	);

	let Error =
		Evaluate_Law(LawKind::Enum::GraphAcyclicContainment, false, "cycle")
			.expect_err("violated law must be refused");

	assert_eq!(Error.Law, LawKind::Enum::GraphAcyclicContainment);

	assert_eq!(Error.Detail, "cycle");

	assert_eq!(Error.As_Str(), "L4");

	assert!(!Error.Statement().is_empty());

	assert!(format!("{Error}").contains("L4"));

	assert!(Evaluate_Law_Rows(&[Held.clone()]).is_empty());

	let Violations = Evaluate_Law_Rows(&[Held.clone(), Violated.clone()]);

	assert_eq!(Violations.len(), 1);

	assert_eq!(Violations[0].Law, LawKind::Enum::GraphAcyclicContainment);

	assert_eq!(Violations[0].Detail, "cycle");

	let Empty = Law_Coverage(&[]).expect("empty coverage is valid");

	assert_eq!(Empty.Body.Ratio.Numerator.0, 0);

	assert_eq!(Empty.Body.Ratio.Denominator.0, LawKind::Enum::ALL.len() as u64);

	assert!(Empty.Validate().is_ok());

	let One =
		Law_Coverage(&[Hold_Law(LawKind::Enum::GraphTypedSchema, "schema")])
			.expect("one held law");

	let Two = Law_Coverage(&[
		Hold_Law(LawKind::Enum::GraphTypedSchema, "schema"),
		Hold_Law(LawKind::Enum::GraphAcyclicContainment, "acyclic"),
	])
	.expect("two held laws");

	assert_eq!(One.Body.Ratio.Numerator.0, 1);

	assert_eq!(Two.Body.Ratio.Numerator.0, 2);

	assert!(Two.Body.Ratio.Numerator.0 >= One.Body.Ratio.Numerator.0);

	assert!(Two.Validate().is_ok());

	let Duplicate = Law_Coverage(&[
		Hold_Law(LawKind::Enum::GraphTypedSchema, "schema"),
		Hold_Law(LawKind::Enum::GraphTypedSchema, "schema-again"),
		Violate_Law(LawKind::Enum::GraphAcyclicContainment, "cycle"),
	])
	.expect("duplicate held laws deduplicate");

	assert_eq!(Duplicate.Body.Ratio.Numerator.0, 1);

	assert_eq!(
		Duplicate.Body.Ratio.Denominator.0,
		LawKind::Enum::ALL.len() as u64
	);
}
