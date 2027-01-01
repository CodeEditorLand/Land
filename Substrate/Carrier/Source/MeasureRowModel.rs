//! # Carrier::MeasureRowModel: measurement algebra laws and typed constructors for canonical measurement Container rows
//!
//! ## Contract
//!
//! - The canonical measurement rows are the `SchemaModel` Container rows
//!   (`ContainerMeasurement`, `ContainerCoverage`, `ContainerFulfillment`,
//!   `ContainerImpact`, `ContainerProgress`, `ContainerCapacity`,
//!   `ContainerBudget`, `ContainerQuota`, `ContainerCost`,
//!   `ContainerScoreRow`), each with Body `MeasurementRowFields::Struct` and
//!   closed `ContainerDimension`.
//! - `Validate_Measurement_Algebra` enforces the measurement laws over one
//!   canonical row payload: ratio dimensions (`Coverage`, `Fulfillment`,
//!   `Progress`, `Rate`) require a positive denominator and never count a
//!   numerator above its denominator; `Impact` never exceeds its total;
//!   `Capacity`/`Budget`/`Quota` never use more than their allowance; `Cost`
//!   requires a positive weight; `Score` must be finite and within 0..=100;
//!   ratio, score and span payloads are always validated.
//! - `New_*` constructors build a validated canonical Container row for each
//!   measurement kind; `Validate_*` re-check a row; `Ratio_Of`/`Percent_Of`
//!   project typed ratios.
//! - One owner: gates and Maintain validators consume this algebra instead of
//!   local stringly measurement rows.
//!
//! ## Limits
//!
//! - Pure typed value algebra; measurement collection, persistence and
//!   reporting stay with the owning Elements and Maintain gates.

use crate::{
	ContainerBudget,
	ContainerCapacity,
	ContainerCost,
	ContainerCoverage,
	ContainerFulfillment,
	ContainerImpact,
	ContainerMeasurement,
	ContainerProgress,
	ContainerQuota,
	ContainerScoreRow,
};

// Closed refusal kinds of the Container measurement algebra.
crate::Define_Closed_Module!(
	ContainerMeasureErrorKind,

	Default = ZeroDenominator,

	ZeroDenominator,

	NumeratorExceedsDenominator,

	ImpactExceedsTotal,

	UsageExceedsAllowance,

	ZeroWeight,

	InvalidScore,

	InvalidPayload
);

/// One measurement law refusal with its typed kind and detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerMeasureError {

	/// Closed refusal kind.
	pub Kind: ContainerMeasureErrorKind::Enum,

	/// Human-readable detail.
	pub Detail: String,
}

impl ContainerMeasureError {

	/// Builds one refusal.
	pub fn New(
		Kind: ContainerMeasureErrorKind::Enum,

		Detail: impl Into<String>,
	) -> Self {
		Self { Kind, Detail: Detail.into() }
	}

	/// Canonical refusal label.
	pub fn As_Str(&self) -> &'static str { self.Kind.As_Str() }
}

impl std::fmt::Display for ContainerMeasureError {

	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			Formatter,

			"container-measure: {}: {}",

			self.Kind.As_Str(),

			self.Detail
		)
	}
}

impl std::error::Error for ContainerMeasureError {}

/// Validates a ratio law: positive denominator and numerator never above
/// denominator.
fn Validate_Ratio(
	Numerator: ContainerCount,

	Denominator: ContainerCount,

	Label: &str,
) -> Result<(), ContainerMeasureError> {

	if Denominator.0 == 0 {
		return Err(ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::ZeroDenominator,

			format!("{Label}: denominator must be positive"),
		));
	}

	if Numerator.0 > Denominator.0 {
		return Err(ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::NumeratorExceedsDenominator,

			format!(
				"{Label}: numerator {} exceeds denominator {} (double counting)",

				Numerator.0, Denominator.0
			),
		));
	}

	Ok(())
}

/// Validates an allowance law: used never exceeds the allowance.
fn Validate_Allowance(
	Used: ContainerCount,

	Allowance: ContainerCount,

	Label: &str,
) -> Result<(), ContainerMeasureError> {

	if Used.0 > Allowance.0 {
		return Err(ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::UsageExceedsAllowance,

			format!(
				"{Label}: used {} exceeds allowance {}",

				Used.0, Allowance.0
			),
		));
	}

	Ok(())
}

/// Enforces the measurement laws over one canonical measurement row payload.
pub fn Validate_Measurement_Algebra(
	Body: &MeasurementRowFields::Struct,
) -> Result<(), ContainerMeasureError> {

	Body.Ratio.Validate().map_err(|Why| {
		ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::InvalidPayload,

			Why,
		)
	})?;

	Body.Score.Validate().map_err(|Why| {
		ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::InvalidScore,

			Why,
		)
	})?;

	Body.Span.Validate().map_err(|Why| {
		ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::InvalidPayload,

			Why,
		)
	})?;

	match Body.Dimension {
		ContainerDimension::Enum::Coverage
		| ContainerDimension::Enum::Fulfillment
		| ContainerDimension::Enum::Progress
		| ContainerDimension::Enum::Rate => {
			Validate_Ratio(
				Body.Ratio.Numerator,

				Body.Ratio.Denominator,

				Body.Dimension.As_Str(),
			)?
		},

		ContainerDimension::Enum::Impact => {
			if Body.Ratio.Denominator.0 == 0 && Body.Ratio.Numerator.0 > 0 {
				return Err(ContainerMeasureError::New(
					ContainerMeasureErrorKind::Enum::ImpactExceedsTotal,

					String::from(
						"impact: affected Containers exceed a zero total",
					),
				));
			}

			if Body.Ratio.Denominator.0 > 0
				&& Body.Ratio.Numerator.0 > Body.Ratio.Denominator.0
			{
				return Err(ContainerMeasureError::New(
					ContainerMeasureErrorKind::Enum::ImpactExceedsTotal,

					format!(
						"impact: affected {} exceeds total {}",

						Body.Ratio.Numerator.0, Body.Ratio.Denominator.0
					),
				));
			}
		},

		ContainerDimension::Enum::Capacity
		| ContainerDimension::Enum::Budget
		| ContainerDimension::Enum::Quota => {
			Validate_Allowance(
				Body.Used,

				Body.Allowance,

				Body.Dimension.As_Str(),
			)?
		},

		ContainerDimension::Enum::Cost => {
			if Body.Weight.0 == 0 {
				return Err(ContainerMeasureError::New(
					ContainerMeasureErrorKind::Enum::ZeroWeight,

					String::from("cost: weight must be positive"),
				));
			}
		},

		ContainerDimension::Enum::Weight => {
			if Body.Weight.0 == 0 && Body.Count.0 > 0 {
				return Err(ContainerMeasureError::New(
					ContainerMeasureErrorKind::Enum::ZeroWeight,

					String::from(
						"weight: positive count requires a positive weight",
					),
				));
			}
		},

		ContainerDimension::Enum::Count
		| ContainerDimension::Enum::Score
		| ContainerDimension::Enum::Span
		| ContainerDimension::Enum::Delta => {},
	}

	Ok(())
}

/// Builds a validated measurement row body for one closed dimension.
fn Body_Of(
	Dimension: ContainerDimension::Enum,

	Count: ContainerCount,

	Weight: ContainerWeight,

	Ratio: ContainerRatio,

	Score: ContainerScore,

	Used: ContainerCount,

	Allowance: ContainerCount,
) -> Result<MeasurementRowFields::Struct, ContainerMeasureError> {

	let Body = MeasurementRowFields::Struct {
		Unit: crate::ContainerUnit,

		Dimension,

		Count,

		Weight,

		Ratio,

		Score,

		Span: ContainerRange::New(ContainerCount::Zero(), Count),

		Delta: ContainerDelta::default(),

		Used,

		Allowance,
	};

	Validate_Measurement_Algebra(&Body)?;

	Ok(Body)
}

/// Builds a validated `ContainerCoverage` row: Covered Containers / Required
/// Containers.
pub fn New_Coverage(
	ID: &str,

	Covered: ContainerCount,

	Required: ContainerCount,
) -> Result<ContainerCoverage, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Coverage,

		Covered,

		ContainerWeight::Zero(),

		ContainerRatio::Coverage(Covered, Required),

		ContainerScore::default(),

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerCoverage::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerFulfillment` row: Fulfilled Containers /
/// Required Containers.
pub fn New_Fulfillment(
	ID: &str,

	Fulfilled: ContainerCount,

	Required: ContainerCount,
) -> Result<ContainerFulfillment, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Fulfillment,

		Fulfilled,

		ContainerWeight::Zero(),

		ContainerRatio::Fulfillment(Fulfilled, Required),

		ContainerScore::default(),

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerFulfillment::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerImpact` row: Affected Containers / Total
/// Containers.
pub fn New_Impact(
	ID: &str,

	Affected: ContainerCount,

	Total: ContainerCount,
) -> Result<ContainerImpact, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Impact,

		Affected,

		ContainerWeight::Zero(),

		ContainerRatio::New(Affected, Total),

		ContainerScore::default(),

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerImpact::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerProgress` row: Done Containers / Total
/// Containers.
pub fn New_Progress(
	ID: &str,

	Done: ContainerCount,

	Total: ContainerCount,
) -> Result<ContainerProgress, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Progress,

		Done,

		ContainerWeight::Zero(),

		ContainerRatio::Progress(Done, Total),

		ContainerScore::default(),

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerProgress::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerCapacity` row: Used slots/entries / Allowance.
pub fn New_Capacity(
	ID: &str,

	Used: ContainerCount,

	Allowance: ContainerCount,
) -> Result<ContainerCapacity, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Capacity,

		Used,

		ContainerWeight::Zero(),

		ContainerRatio::default(),

		ContainerScore::default(),

		Used,

		Allowance,
	)?;

	Ok(ContainerCapacity::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerBudget` row: Used allowance units / Allowance.
pub fn New_Budget(
	ID: &str,

	Used: ContainerCount,

	Allowance: ContainerCount,
) -> Result<ContainerBudget, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Budget,

		Used,

		ContainerWeight::Zero(),

		ContainerRatio::default(),

		ContainerScore::default(),

		Used,

		Allowance,
	)?;

	Ok(ContainerBudget::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerQuota` row: Used quota units / Allowance.
pub fn New_Quota(
	ID: &str,

	Used: ContainerCount,

	Allowance: ContainerCount,
) -> Result<ContainerQuota, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Quota,

		Used,

		ContainerWeight::Zero(),

		ContainerRatio::default(),

		ContainerScore::default(),

		Used,

		Allowance,
	)?;

	Ok(ContainerQuota::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerCost` row: Used Container count /
/// ContainerWeight.
pub fn New_Cost(
	ID: &str,

	Used: ContainerCount,

	Weight: ContainerWeight,
) -> Result<ContainerCost, ContainerMeasureError> {

	let Body = Body_Of(
		ContainerDimension::Enum::Cost,

		Used,

		Weight,

		ContainerRatio::default(),

		ContainerScore::default(),

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerCost::From_Body(ID.to_string(), Body))
}

/// Builds a validated `ContainerScoreRow` row: weighted score over a positive
/// Measured count.
pub fn New_Score_Row(
	ID: &str,

	Score: ContainerScore,

	Measured: ContainerCount,
) -> Result<ContainerScoreRow, ContainerMeasureError> {

	if Measured.0 == 0 {
		return Err(ContainerMeasureError::New(
			ContainerMeasureErrorKind::Enum::ZeroDenominator,

			String::from("score-row: measured count must be positive"),
		));
	}

	let Body = Body_Of(
		ContainerDimension::Enum::Score,

		Measured,

		Score.Weight,

		ContainerRatio::default(),

		Score,

		ContainerCount::Zero(),

		ContainerCount::Zero(),
	)?;

	Ok(ContainerScoreRow::From_Body(ID.to_string(), Body))
}

/// Builds a validated generic `ContainerMeasurement` row for one closed
/// dimension.
pub fn New_Measurement(
	ID: &str,

	Dimension: ContainerDimension::Enum,

	Count: ContainerCount,

	Weight: ContainerWeight,

	Ratio: ContainerRatio,

	Score: ContainerScore,

	Used: ContainerCount,

	Allowance: ContainerCount,
) -> Result<ContainerMeasurement, ContainerMeasureError> {

	let Body =
		Body_Of(Dimension, Count, Weight, Ratio, Score, Used, Allowance)?;

	Ok(ContainerMeasurement::From_Body(ID.to_string(), Body))
}

/// Re-checks one canonical measurement row payload.
pub fn Validate_Measurement_Row_Algebra(
	Body: &MeasurementRowFields::Struct,
) -> Result<(), ContainerMeasureError> {

	Validate_Measurement_Algebra(Body)
}

/// Projects the typed ratio of a canonical measurement row.
pub fn Ratio_Of(Body: &MeasurementRowFields::Struct) -> Option<ContainerRatio> {

	if Body.Ratio.Denominator.0 == 0 { None } else { Some(Body.Ratio) }
}

/// Projects the ratio percent of a canonical measurement row (0.0 when no
/// positive denominator).
pub fn Percent_Of(Body: &MeasurementRowFields::Struct) -> f64 {

	Ratio_Of(Body).map(|Each| Each.Percent()).unwrap_or(0.0)
}

use crate::{
	ContainerCount,
	ContainerDelta,
	ContainerDimension,
	ContainerRange,
	ContainerRatio,
	ContainerScore,
	ContainerUnit,
	ContainerWeight,
	MeasurementRowFields,
};
