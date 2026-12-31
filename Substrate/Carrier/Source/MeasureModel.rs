//! # Carrier::MeasureModel: Container single-unit measurement algebra value types
//!
//! ## Contract
//!
//! - Container is the single unit of measurement: 1 Container = 1 C
//!   (`ContainerUnit`).
//! - `ContainerCount(u64)` and `ContainerWeight(u64)` are distinct typed
//!   quantities; `ContainerRatio` { Numerator, Denominator } is distinct from
//!   both (no mixing without conversion).
//! - `ContainerDimension::Enum` is closed: Count, Weight, Coverage,
//!   Fulfillment, Impact, Progress, Capacity, Budget, Quota, Cost, Score, Rate,
//!   Span, Delta.
//! - `ContainerQuantity<Dimension>` carries Count+Weight for one typed
//!   dimension marker; `ContainerRange`/`ContainerSpan`/`ContainerWindow`,
//!   `ContainerDelta`/`ContainerDiff`/ `ContainerChangeSet`, `ContainerRate`,
//!   `ContainerScore` and `ContainerMeasure` are the typed value algebra (the
//!   canonical Measure slot payload; `MeasureFields` is deleted).
//! - `ContainerSample`, `ContainerSeries`, `ContainerHistogram`,
//!   `ContainerDistribution` carry typed measurement samples.
//! - Laws: single unit; 1 C atom; closed dimensions; disjoint-set additivity;
//!   no double counting.
//!
//! ## Limits
//!
//! - Value types only; measurement rows and gates stay with the owning Elements
//!   and task-27.

/// The single Container unit of measurement: 1 Container = 1 C.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Hash,
	PartialOrd,
	Ord,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerUnit;
impl ContainerUnit {
	/// Canonical unit symbol.
	pub const Symbol: &'static str = "C";
	/// The one unit value.
	pub const fn One() -> Self { ContainerUnit }
}
impl std::fmt::Display for ContainerUnit {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(Self::Symbol)
	}
}
/// Canonical one-Container unit constant (1 C).
pub const C: ContainerUnit = ContainerUnit;

/// Typed Container count (u64); one Container = one count.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Hash,
	PartialOrd,
	Ord,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerCount(pub u64);
impl ContainerCount {
	/// Builds one count.
	pub const fn New(Value: u64) -> Self { ContainerCount(Value) }
	/// Zero count.
	pub const fn Zero() -> Self { ContainerCount(0) }
	/// One count (1 C).
	pub const fn One() -> Self { ContainerCount(1) }
	/// Raw value.
	pub const fn Value(self) -> u64 { self.0 }
	/// Raw value (alias).
	pub const fn As_U64(self) -> u64 { self.0 }
	/// Checked addition (None on overflow).
	pub fn Checked_Add(self, Other: Self) -> Option<Self> {
		self.0.checked_add(Other.0).map(ContainerCount)
	}
	/// Saturating addition.
	pub fn Saturating_Add(self, Other: Self) -> Self {
		ContainerCount(self.0.saturating_add(Other.0))
	}
	/// Saturating subtraction.
	pub fn Saturating_Sub(self, Other: Self) -> Self {
		ContainerCount(self.0.saturating_sub(Other.0))
	}
}
impl std::ops::Add for ContainerCount {
	type Output = Self;
	fn add(self, Other: Self) -> Self { self.Saturating_Add(Other) }
}
impl std::ops::AddAssign for ContainerCount {
	fn add_assign(&mut self, Other: Self) {
		*self = self.Saturating_Add(Other);
	}
}
impl std::iter::Sum for ContainerCount {
	fn sum<I: Iterator<Item = Self>>(Iter: I) -> Self {
		Iter.fold(ContainerCount::Zero(), |Total, Each| {
			Total.Saturating_Add(Each)
		})
	}
}
impl From<u64> for ContainerCount {
	fn from(Value: u64) -> Self { ContainerCount(Value) }
}
impl From<ContainerCount> for u64 {
	fn from(Value: ContainerCount) -> Self { Value.0 }
}
impl std::fmt::Display for ContainerCount {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}{}", self.0, ContainerUnit::Symbol)
	}
}

/// Typed Container weight (u64); weight is the sum of ContainerWeight values.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Hash,
	PartialOrd,
	Ord,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerWeight(pub u64);
impl ContainerWeight {
	/// Builds one weight.
	pub const fn New(Value: u64) -> Self { ContainerWeight(Value) }
	/// Zero weight.
	pub const fn Zero() -> Self { ContainerWeight(0) }
	/// Raw value.
	pub const fn Value(self) -> u64 { self.0 }
	/// Saturating addition.
	pub fn Saturating_Add(self, Other: Self) -> Self {
		ContainerWeight(self.0.saturating_add(Other.0))
	}
}
impl std::ops::Add for ContainerWeight {
	type Output = Self;
	fn add(self, Other: Self) -> Self { self.Saturating_Add(Other) }
}
impl std::ops::AddAssign for ContainerWeight {
	fn add_assign(&mut self, Other: Self) {
		*self = self.Saturating_Add(Other);
	}
}
impl std::iter::Sum for ContainerWeight {
	fn sum<I: Iterator<Item = Self>>(Iter: I) -> Self {
		Iter.fold(ContainerWeight::Zero(), |Total, Each| {
			Total.Saturating_Add(Each)
		})
	}
}
impl From<u64> for ContainerWeight {
	fn from(Value: u64) -> Self { ContainerWeight(Value) }
}
impl From<ContainerWeight> for u64 {
	fn from(Value: ContainerWeight) -> Self { Value.0 }
}
impl std::fmt::Display for ContainerWeight {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}w", self.0)
	}
}

/// Typed Container ratio: covered/required, fulfilled/required, done/total or
/// weighted score.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerRatio {
	/// Numerator count.
	pub Numerator: ContainerCount,
	/// Denominator count.
	pub Denominator: ContainerCount,
}
impl ContainerRatio {
	/// Builds one ratio.
	pub const fn New(
		Numerator: ContainerCount,
		Denominator: ContainerCount,
	) -> Self {
		Self { Numerator, Denominator }
	}
	/// Coverage ratio: Covered Containers / Required Containers.
	pub const fn Coverage(
		Covered: ContainerCount,
		Required: ContainerCount,
	) -> Self {
		Self { Numerator: Covered, Denominator: Required }
	}
	/// Fulfillment ratio: Fulfilled Containers / Required Containers.
	pub const fn Fulfillment(
		Fulfilled: ContainerCount,
		Required: ContainerCount,
	) -> Self {
		Self { Numerator: Fulfilled, Denominator: Required }
	}
	/// Progress ratio: Done Containers / Total Containers.
	pub const fn Progress(Done: ContainerCount, Total: ContainerCount) -> Self {
		Self { Numerator: Done, Denominator: Total }
	}
	/// Ratio value when the denominator is positive.
	pub fn Value(&self) -> Option<f64> {
		if self.Denominator.0 == 0 {
			None
		} else {
			Some(self.Numerator.0 as f64 / self.Denominator.0 as f64)
		}
	}
	/// Ratio value (0.0 for an empty denominator).
	pub fn Ratio(&self) -> f64 { self.Value().unwrap_or(0.0) }
	/// Percent value (0.0..=100.0 for valid ratios).
	pub fn Percent(&self) -> f64 { self.Ratio() * 100.0 }
	/// Whether the numerator is zero.
	pub fn Is_Empty(&self) -> bool { self.Numerator.0 == 0 }
	/// Validates the ratio: a positive numerator requires a positive
	/// denominator.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Denominator.0 == 0 && self.Numerator.0 > 0 {
			return Err(String::from(
				"container-ratio: positive numerator requires a positive denominator",
			));
		}
		Ok(())
	}
}

// Closed Container dimension family.
crate::Define_Closed_Module!(
	ContainerDimension,
	Default = Count,
	Count,
	Weight,
	Coverage,
	Fulfillment,
	Impact,
	Progress,
	Capacity,
	Budget,
	Quota,
	Cost,
	Score,
	Rate,
	Span,
	Delta
);
impl ContainerDimension::Enum {
	/// The single Container unit of this dimension.
	pub const fn Unit(self) -> super::ContainerUnit { super::ContainerUnit }
}

/// Typed dimension marker trait for ContainerQuantity<Dimension>.
pub trait QuantityDimension: 'static {
	/// The closed dimension of this marker.
	const Dimension: ContainerDimension::Enum;
}
macro_rules! Define_Dimension {
	($Name:ident, $Dimension:ident) => {
		/// Typed quantity dimension marker.
		#[derive(
			Debug,
			Clone,
			Copy,
			PartialEq,
			Eq,
			Default,
			serde::Serialize,
			serde::Deserialize,
		)]
		pub struct $Name;
		impl QuantityDimension for $Name {
			const Dimension: ContainerDimension::Enum =
				ContainerDimension::Enum::$Dimension;
		}
	};
}
Define_Dimension!(CountDimension, Count);
Define_Dimension!(WeightDimension, Weight);
Define_Dimension!(CoverageDimension, Coverage);
Define_Dimension!(FulfillmentDimension, Fulfillment);
Define_Dimension!(ImpactDimension, Impact);
Define_Dimension!(ProgressDimension, Progress);
Define_Dimension!(CapacityDimension, Capacity);
Define_Dimension!(BudgetDimension, Budget);
Define_Dimension!(QuotaDimension, Quota);
Define_Dimension!(CostDimension, Cost);
Define_Dimension!(ScoreDimension, Score);
Define_Dimension!(RateDimension, Rate);
Define_Dimension!(SpanDimension, Span);
Define_Dimension!(DeltaDimension, Delta);

/// Typed Container quantity for one dimension marker (Count + Weight).
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerQuantity<Dimension: QuantityDimension = CountDimension> {
	/// Count part.
	pub Count: ContainerCount,
	/// Weight part.
	pub Weight: ContainerWeight,
	Marker: std::marker::PhantomData<fn() -> Dimension>,
}
impl<Dimension: QuantityDimension> ContainerQuantity<Dimension> {
	/// Builds one typed quantity.
	pub fn New(Count: ContainerCount, Weight: ContainerWeight) -> Self {
		Self { Count, Weight, Marker: std::marker::PhantomData }
	}
	/// Closed dimension of this quantity.
	pub fn Dimension(&self) -> ContainerDimension::Enum { Dimension::Dimension }
}

/// Typed Container range/span/window: Start..End counts.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerRange {
	/// Inclusive start.
	pub Start: ContainerCount,
	/// Exclusive end.
	pub End: ContainerCount,
}
impl ContainerRange {
	/// Builds one range.
	pub const fn New(Start: ContainerCount, End: ContainerCount) -> Self {
		Self { Start, End }
	}
	/// Range length (saturating when End < Start).
	pub fn Len(&self) -> ContainerCount { self.End.Saturating_Sub(self.Start) }
	/// Whether the range is empty.
	pub const fn Is_Empty(&self) -> bool { self.End.0 <= self.Start.0 }
	/// Whether the count lies in [Start, End).
	pub const fn Contains(&self, Value: ContainerCount) -> bool {
		Value.0 >= self.Start.0 && Value.0 < self.End.0
	}
	/// Validates Start <= End.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Start.0 > self.End.0 {
			return Err(String::from(
				"container-range: start must not exceed end",
			));
		}
		Ok(())
	}
}
/// Alias: `ContainerSpan` is `ContainerRange`.
pub type ContainerSpan = ContainerRange;
/// Alias: `ContainerWindow` is `ContainerRange`.
pub type ContainerWindow = ContainerRange;

/// Typed Container delta: added/removed/changed Container counts.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerDelta {
	/// Added containers.
	pub Added: ContainerCount,
	/// Removed containers.
	pub Removed: ContainerCount,
	/// Changed containers.
	pub Changed: ContainerCount,
}
impl ContainerDelta {
	/// Builds one delta.
	pub const fn New(
		Added: ContainerCount,
		Removed: ContainerCount,
		Changed: ContainerCount,
	) -> Self {
		Self { Added, Removed, Changed }
	}
	/// Total affected containers (Added + Removed + Changed).
	pub fn Total(&self) -> ContainerCount {
		self.Added.Saturating_Add(self.Removed).Saturating_Add(self.Changed)
	}
	/// Net change (Added - Removed).
	pub fn Net(&self) -> i64 { self.Added.0 as i64 - self.Removed.0 as i64 }
	/// Whether no container changed.
	pub fn Is_Empty(&self) -> bool {
		self.Added.0 == 0 && self.Removed.0 == 0 && self.Changed.0 == 0
	}
}
/// Alias: `ContainerDiff` is `ContainerDelta`.
pub type ContainerDiff = ContainerDelta;
/// Alias: `ContainerChangeSet` is `ContainerDelta`.
pub type ContainerChangeSet = ContainerDelta;

/// Typed Container rate: Count per Span.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerRate {
	/// Count in the span.
	pub Count: ContainerCount,
	/// Span over which the count is measured.
	pub Span: ContainerRange,
}
impl ContainerRate {
	/// Builds one rate.
	pub const fn New(Count: ContainerCount, Span: ContainerRange) -> Self {
		Self { Count, Span }
	}
	/// Rate value when the span is non-empty.
	pub fn Value(&self) -> Option<f64> {
		let Len = self.Span.Len().0;
		if Len == 0 { None } else { Some(self.Count.0 as f64 / Len as f64) }
	}
	/// Validates that a positive count has a non-empty span.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Count.0 > 0 && self.Span.Len().0 == 0 {
			return Err(String::from(
				"container-rate: positive count requires a non-empty span",
			));
		}
		Ok(())
	}
}

/// Typed weighted Container score (0..=100).
#[derive(
	Debug, Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerScore {
	/// Score value (0..=100).
	pub Score: f64,
	/// Weight of the score.
	pub Weight: ContainerWeight,
}
impl Eq for ContainerScore {}
impl std::fmt::Display for ContainerScore {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{:.2}", self.Score)
	}
}
impl std::fmt::Display for ContainerRatio {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{:.2}%", self.Percent())
	}
}
impl ContainerScore {
	/// Builds one score.
	pub const fn New(Score: f64, Weight: ContainerWeight) -> Self {
		Self { Score, Weight }
	}
	/// Score value.
	pub const fn Value(self) -> f64 { self.Score }
	/// Validates that the score is finite and within 0..=100.
	pub fn Validate(&self) -> Result<(), String> {
		if !self.Score.is_finite() || self.Score < 0.0 || self.Score > 100.0 {
			return Err(String::from(
				"container-score: score must be finite and within 0..=100",
			));
		}
		Ok(())
	}
}

/// Canonical typed Measure value: unit, count, weight, coverage, fulfillment,
/// support score, disabled.
#[derive(
	Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerMeasure {
	/// Single unit of measurement (1 C).
	pub Unit: ContainerUnit,
	/// Container count.
	pub Count: ContainerCount,
	/// Container weight.
	pub Weight: ContainerWeight,
	/// Coverage ratio.
	pub Coverage: ContainerRatio,
	/// Fulfillment ratio.
	pub Fulfillment: ContainerRatio,
	/// Weighted support score.
	pub Support_Score: ContainerScore,
	/// Disabled container count.
	pub Disabled: ContainerCount,
}
impl Eq for ContainerMeasure {}
impl ContainerMeasure {
	/// Empty measure.
	pub fn New() -> Self { Self::default() }
	/// Validates ratios and score.
	pub fn Validate(&self) -> Result<(), String> {
		self.Coverage.Validate()?;
		self.Fulfillment.Validate()?;
		self.Support_Score.Validate()?;
		Ok(())
	}
	/// Coverage ratio constructor (Covered / Required).
	pub const fn Coverage_Of(
		Covered: ContainerCount,
		Required: ContainerCount,
	) -> ContainerRatio {
		ContainerRatio::Coverage(Covered, Required)
	}
	/// Fulfillment ratio constructor (Fulfilled / Required).
	pub const fn Fulfillment_Of(
		Fulfilled: ContainerCount,
		Required: ContainerCount,
	) -> ContainerRatio {
		ContainerRatio::Fulfillment(Fulfilled, Required)
	}
	/// Progress ratio constructor (Done / Total).
	pub const fn Progress_Of(
		Done: ContainerCount,
		Total: ContainerCount,
	) -> ContainerRatio {
		ContainerRatio::Progress(Done, Total)
	}

	/// Adds another measure (counts/weights/disabled add; ratios recomputed
	/// from counts).
	pub fn Add(&mut self, Other: &ContainerMeasure) {
		self.Count = self.Count.Saturating_Add(Other.Count);
		self.Weight = self.Weight.Saturating_Add(Other.Weight);
		self.Disabled = self.Disabled.Saturating_Add(Other.Disabled);
	}
}

/// Typed measurement sample for one dimension.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ContainerSample {
	/// Dimension of the sample.
	pub Dimension: ContainerDimension::Enum,
	/// Sampled count.
	pub Value: ContainerCount,
	/// Sample weight.
	pub Weight: ContainerWeight,
}
/// Typed series of samples for one dimension.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerSeries {
	/// Dimension of the series.
	pub Dimension: ContainerDimension::Enum,
	/// Ordered samples.
	pub Samples: Vec<ContainerSample>,
}
/// Typed histogram over Container ranges.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerHistogram {
	/// Dimension of the histogram.
	pub Dimension: ContainerDimension::Enum,
	/// Buckets.
	pub Buckets: Vec<ContainerRange>,
	/// Counts per bucket.
	pub Counts: Vec<ContainerCount>,
}
/// Alias: `ContainerDistribution` is `ContainerHistogram`.
pub type ContainerDistribution = ContainerHistogram;
