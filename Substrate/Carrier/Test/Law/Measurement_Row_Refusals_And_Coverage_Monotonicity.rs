//! # Carrier::Test::Law::Measurement_Row_Refusals_And_Coverage_Monotonicity: measurement law refusals
//!
//! ## Contract
//!
//! - New_Coverage refuses a zero denominator and a numerator above its
//!   denominator with the closed ContainerMeasureErrorKind; valid coverage
//!   validates.
//! - New_Fulfillment follows the same ratio law; New_Capacity refuses usage
//!   above allowance; New_Cost refuses zero weight; New_Score_Row refuses zero
//!   measured count and invalid score.
//! - Refusals carry a non-empty typed label and detail (L7/L8/L14).

use Carrier::{
	ContainerCount,
	ContainerMeasureErrorKind,
	ContainerScore,
	ContainerWeight,
	New_Capacity,
	New_Cost,
	New_Coverage,
	New_Fulfillment,
	New_Score_Row,
};

#[test]
fn Refuse_Invalid_Measurement_Rows_And_Measure_Coverage_Monotonicity() {
	let Valid = New_Coverage(
		"Coverage:valid",
		ContainerCount::New(2),
		ContainerCount::New(4),
	)
	.expect("valid coverage");

	assert!(Valid.Validate().is_ok());

	assert_eq!(Valid.Body.Ratio.Numerator, ContainerCount::New(2));

	assert_eq!(Valid.Body.Ratio.Denominator, ContainerCount::New(4));

	let Zero = New_Coverage(
		"Coverage:zero",
		ContainerCount::Zero(),
		ContainerCount::Zero(),
	)
	.expect_err("zero denominator must be refused");

	assert_eq!(Zero.Kind, ContainerMeasureErrorKind::Enum::ZeroDenominator);

	assert!(!Zero.As_Str().is_empty());

	assert!(!Zero.Detail.is_empty());

	let Overflow = New_Coverage(
		"Coverage:overflow",
		ContainerCount::New(3),
		ContainerCount::New(2),
	)
	.expect_err("numerator above denominator must be refused");

	assert_eq!(
		Overflow.Kind,
		ContainerMeasureErrorKind::Enum::NumeratorExceedsDenominator
	);

	let Fulfilled = New_Fulfillment(
		"Fulfillment:valid",
		ContainerCount::New(1),
		ContainerCount::New(3),
	)
	.expect("valid fulfillment");

	assert!(Fulfilled.Validate().is_ok());

	assert_eq!(
		New_Fulfillment(
			"Fulfillment:overflow",
			ContainerCount::New(4),
			ContainerCount::New(3)
		)
		.expect_err("fulfilled above required must be refused")
		.Kind,
		ContainerMeasureErrorKind::Enum::NumeratorExceedsDenominator
	);

	let Capacity = New_Capacity(
		"Capacity:valid",
		ContainerCount::New(1),
		ContainerCount::New(2),
	)
	.expect("valid capacity");

	assert!(Capacity.Validate().is_ok());

	assert_eq!(
		New_Capacity(
			"Capacity:overflow",
			ContainerCount::New(3),
			ContainerCount::New(2)
		)
		.expect_err("usage above allowance must be refused")
		.Kind,
		ContainerMeasureErrorKind::Enum::UsageExceedsAllowance
	);

	let Cost =
		New_Cost("Cost:valid", ContainerCount::New(1), ContainerWeight::New(2))
			.expect("valid cost");

	assert!(Cost.Validate().is_ok());

	assert_eq!(
		New_Cost("Cost:zero", ContainerCount::New(1), ContainerWeight::Zero())
			.expect_err("zero weight cost must be refused")
			.Kind,
		ContainerMeasureErrorKind::Enum::ZeroWeight
	);

	let Score = New_Score_Row(
		"Score:valid",
		ContainerScore::New(80.0, ContainerWeight::New(2)),
		ContainerCount::New(1),
	)
	.expect("valid score row");

	assert!(Score.Validate().is_ok());

	assert_eq!(
		New_Score_Row(
			"Score:zero",
			ContainerScore::New(80.0, ContainerWeight::New(2)),
			ContainerCount::Zero(),
		)
		.expect_err("zero measured count must be refused")
		.Kind,
		ContainerMeasureErrorKind::Enum::ZeroDenominator
	);

	assert_eq!(
		New_Score_Row(
			"Score:invalid",
			ContainerScore::New(101.0, ContainerWeight::New(2)),
			ContainerCount::New(1),
		)
		.expect_err("out-of-range score must be refused")
		.Kind,
		ContainerMeasureErrorKind::Enum::InvalidScore
	);
}
