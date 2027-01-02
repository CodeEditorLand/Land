//! # Hosted::Stage::Budget: portable relative performance budget evaluation
//!
//! ## Contract
//!
//! - `BASIS_POINTS`: 10_000, one hundred percent in basis points.
//! - `Policy { Regression_Basis_Points, Improvement_Basis_Points,
//!   Minimum_Samples }`: relative-only thresholds expressed in basis points
//!   (1/100 of a percent); no absolute time, byte or count thresholds.
//! - `Policy::Evaluate(Baseline, Measured) -> Evaluation`: pure single-value
//!   comparison; computes `Measured / Baseline` in basis points through a
//!   `u128` intermediate, delta relative to `BASIS_POINTS`; a zero baseline is
//!   `Incomparable` unless both values are zero (`Within`); a regression is
//!   reported when the delta exceeds `Regression_Basis_Points`, an improvement
//!   when the decline exceeds `Improvement_Basis_Points`, otherwise `Within`.
//!   Single values are treated as one sample each and ignore `Minimum_Samples`.
//! - `Policy::Evaluate_Samples(Baseline, Measured) -> Evaluation`: compares
//!   medians and returns `Incomparable` when either sample set is smaller than
//!   `Minimum_Samples`; otherwise the same ratio verdict on the medians.
//! - `Evaluation { Verdict, Baseline, Measured, Ratio_Basis_Points,
//!   Delta_Basis_Points, Tolerance_Basis_Points, Baseline_Samples,
//!   Measured_Samples }`: typed result; `Verdict::{Improved, Within, Regressed,
//!   Incomparable}` with canonical kebab spellings.
//! - `Evaluate(Baseline, Measured, Tolerance_Basis_Points) -> Evaluation`:
//!   convenience with symmetric tolerance and single-sample semantics.
//! - `Median(&[u64]) -> Option<u64>`: lower-middle integer median of a sample
//!   set (average of the two middle values for even counts, rounded down).
//! - `Policy::Default`: 15% regression and improvement tolerance with three
//!   required samples.
//! - `Sample { Benchmark, Dimension, Unit, Values, Source }`: one named
//!   benchmark's recorded values and provenance in the structured report.
//! - `Evaluation_Row { Benchmark, Dimension, Unit, Baseline, Measured,
//!   Evaluation }`: one benchmark's baseline/measured values and relative
//!   verdict.
//! - `Report { Schema, Baseline, Measured, Evaluations }`: the structured
//!   `land.performance.report/1` document; `Render_JSON`/`Parse_JSON` encode
//!   and decode it, while `Write`/`Read` are explicit human-readable report
//!   exports through `Hosted::File`. Internal host-local storage belongs to the
//!   existing cache owner (`Hosted::Stage::Cache`).
//! - `Report::Regressions` and `Report::Overall_Verdict`: meaningful
//!   regressions only; `Incomparable` and missing data never count as
//!   regressions.
//!
//! ## Limits
//!
//! - Ratios only: no host-specific absolute ceilings; callers supply paired
//!   baseline/measured values from the same host and run class, and keep
//!   single-sample comparison explicit for metrics such as generated/bundle
//!   size.
//! - Pure arithmetic: no timers, storage, environment reads or cache state.

/// Schema tag of one structured performance report.
pub const REPORT_SCHEMA: &str = "land.performance.report/1";

/// Basis points in one hundred percent.
pub const BASIS_POINTS: u64 = 10_000;

/// Default regression tolerance: fifteen percent in basis points.
pub const DEFAULT_REGRESSION_BASIS_POINTS: u32 = 1_500;

/// Default improvement tolerance: fifteen percent in basis points.
pub const DEFAULT_IMPROVEMENT_BASIS_POINTS: u32 = 1_500;

/// Default minimum samples for timing and memory comparisons.
pub const DEFAULT_MINIMUM_SAMPLES: usize = 3;

/// Relative-only performance budget policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Relative growth above the baseline that counts as a regression, in
	/// basis points.
	pub Regression_Basis_Points: u32,

	/// Relative decline below the baseline that counts as an improvement, in
	/// basis points.
	pub Improvement_Basis_Points: u32,

	/// Minimum samples required before `Evaluate_Samples` compares medians.
	pub Minimum_Samples: usize,
}

impl Default for Policy {
	fn default() -> Self {
		Policy {
			Regression_Basis_Points: DEFAULT_REGRESSION_BASIS_POINTS,

			Improvement_Basis_Points: DEFAULT_IMPROVEMENT_BASIS_POINTS,

			Minimum_Samples: DEFAULT_MINIMUM_SAMPLES,
		}
	}
}

impl Policy {
	/// Build a relative-only policy with explicit tolerances and sample floor.
	pub const fn New(
		Regression_Basis_Points: u32,

		Improvement_Basis_Points: u32,

		Minimum_Samples: usize,
	) -> Self {
		Policy {
			Regression_Basis_Points,

			Improvement_Basis_Points,

			Minimum_Samples,
		}
	}

	/// Compare two single values under this policy's relative tolerances.
	///
	/// `Minimum_Samples` is not applied: a single baseline/measured pair is
	/// one sample each by construction.
	pub fn Evaluate(&self, Baseline: u64, Measured: u64) -> Evaluation {
		Evaluate_With_Tolerance(
			Baseline,
			Measured,
			self.Regression_Basis_Points,
			self.Improvement_Basis_Points,
		)
	}

	/// Compare the medians of two sample sets, requiring `Minimum_Samples`.
	pub fn Evaluate_Samples(
		&self,

		Baseline: &[u64],

		Measured: &[u64],
	) -> Evaluation {
		if Baseline.len() < self.Minimum_Samples
			|| Measured.len() < self.Minimum_Samples
		{
			return Evaluation {
				Verdict: Verdict::Incomparable,

				Baseline: Median(Baseline).unwrap_or(0),

				Measured: Median(Measured).unwrap_or(0),

				Ratio_Basis_Points: None,

				Delta_Basis_Points: None,

				Tolerance_Basis_Points: self.Regression_Basis_Points,

				Baseline_Samples: Baseline.len(),

				Measured_Samples: Measured.len(),
			};
		}

		let Baseline_Value = Median(Baseline).unwrap_or(0);

		let Measured_Value = Median(Measured).unwrap_or(0);

		let mut Outcome = self.Evaluate(Baseline_Value, Measured_Value);

		Outcome.Baseline_Samples = Baseline.len();

		Outcome.Measured_Samples = Measured.len();

		Outcome
	}
}

/// Relative budget verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
	/// Measured value is below the baseline beyond the improvement tolerance.
	Improved,

	/// Measured value is within both relative tolerances.
	Within,

	/// Measured value is above the baseline beyond the regression tolerance.
	Regressed,

	/// The pair cannot be compared relatively (zero baseline or too few
	/// samples).
	Incomparable,
}

impl Verdict {
	/// Canonical kebab-case word used in JSON and text renderings.
	pub fn As_Str(self) -> &'static str {
		match self {
			Verdict::Improved => "improved",

			Verdict::Within => "within",

			Verdict::Regressed => "regressed",

			Verdict::Incomparable => "incomparable",
		}
	}
}

impl serde::Serialize for Verdict {
	fn serialize<S>(&self, Serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer, {
		Serializer.serialize_str(self.As_Str())
	}
}

impl<'de> serde::Deserialize<'de> for Verdict {
	fn deserialize<D>(Deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>, {
		let Text = String::deserialize(Deserializer)?;

		match Text.as_str() {
			"improved" => Ok(Verdict::Improved),

			"within" => Ok(Verdict::Within),

			"regressed" => Ok(Verdict::Regressed),

			"incomparable" => Ok(Verdict::Incomparable),

			Other => {
				Err(serde::de::Error::unknown_variant(
					Other,
					&["improved", "within", "regressed", "incomparable"],
				))
			},
		}
	}
}

/// Result of one relative budget comparison.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Evaluation {
	/// Relative verdict under the policy.
	pub Verdict: Verdict,

	/// Representative baseline value (median for sample sets).
	pub Baseline: u64,

	/// Representative measured value (median for sample sets).
	pub Measured: u64,

	/// `Measured / Baseline * BASIS_POINTS`, when the baseline is nonzero.
	pub Ratio_Basis_Points: Option<u32>,

	/// Signed difference from `BASIS_POINTS` in basis points.
	pub Delta_Basis_Points: Option<i64>,

	/// Regression tolerance applied to the comparison, in basis points.
	pub Tolerance_Basis_Points: u32,

	/// Number of baseline samples.
	pub Baseline_Samples: usize,

	/// Number of measured samples.
	pub Measured_Samples: usize,
}

impl Evaluation {
	/// Whether the comparison reports a meaningful regression.
	pub fn Is_Regression(&self) -> bool { self.Verdict == Verdict::Regressed }
}

/// Compare two single values with symmetric regression/improvement tolerance.
pub fn Evaluate(
	Baseline: u64,

	Measured: u64,

	Tolerance_Basis_Points: u32,
) -> Evaluation {
	Evaluate_With_Tolerance(
		Baseline,
		Measured,
		Tolerance_Basis_Points,
		Tolerance_Basis_Points,
	)
}

/// Relative ratio in basis points; `None` when `Baseline` is zero.
pub fn Ratio_Basis_Points(Baseline: u64, Measured: u64) -> Option<u32> {
	if Baseline == 0 {
		return None;
	}

	let Scaled = u128::from(Measured).saturating_mul(u128::from(BASIS_POINTS))
		/ u128::from(Baseline);

	u32::try_from(Scaled).ok()
}

/// Integer median of a sample set: the middle value, or the floor of the
/// mean of the two middle values for an even count.
pub fn Median(Samples: &[u64]) -> Option<u64> {
	if Samples.is_empty() {
		return None;
	}

	let mut Sorted = Samples.to_vec();

	Sorted.sort_unstable();

	let Middle = Sorted.len() / 2;

	if Sorted.len() % 2 == 1 {
		return Some(Sorted[Middle]);
	}

	let Low = Sorted[Middle - 1];

	let High = Sorted[Middle];

	Some(Low + (High - Low) / 2)
}

fn Evaluate_With_Tolerance(
	Baseline: u64,

	Measured: u64,

	Regression_Basis_Points: u32,

	Improvement_Basis_Points: u32,
) -> Evaluation {
	if Baseline == 0 {
		let Outcome =
			if Measured == 0 { Verdict::Within } else { Verdict::Incomparable };

		let Ratio =
			if Measured == 0 { Some(BASIS_POINTS as u32) } else { None };

		return Evaluation {
			Verdict: Outcome,

			Baseline,

			Measured,

			Ratio_Basis_Points: Ratio,

			Delta_Basis_Points: Ratio
				.map(|Each| i64::from(Each) - BASIS_POINTS as i64),

			Tolerance_Basis_Points: Regression_Basis_Points,

			Baseline_Samples: 1,

			Measured_Samples: 1,
		};
	}

	let Ratio = Ratio_Basis_Points(Baseline, Measured);

	let Delta = Ratio.map(|Each| i64::from(Each) - BASIS_POINTS as i64);

	let Outcome = match Delta {
		Some(Value) if Value > i64::from(Regression_Basis_Points) => {
			Verdict::Regressed
		},

		Some(Value) if -Value > i64::from(Improvement_Basis_Points) => {
			Verdict::Improved
		},

		Some(_) => Verdict::Within,

		None => Verdict::Incomparable,
	};

	Evaluation {
		Verdict: Outcome,

		Baseline,

		Measured,

		Ratio_Basis_Points: Ratio,

		Delta_Basis_Points: Delta,

		Tolerance_Basis_Points: Regression_Basis_Points,

		Baseline_Samples: 1,

		Measured_Samples: 1,
	}
}

/// One named benchmark's recorded values and provenance.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sample {
	/// Stable benchmark identifier.
	pub Benchmark: String,

	/// Performance dimension label (for example `warm-build`).
	pub Dimension: String,

	/// Value unit (`milliseconds` or `bytes`).
	pub Unit: String,

	/// Recorded values for this benchmark.
	pub Values: Vec<u64>,

	/// Provenance of the values (trace path or owning report).
	pub Source: String,
}

/// One benchmark's relative evaluation inside a structured report.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Evaluation_Row {
	/// Stable benchmark identifier.
	pub Benchmark: String,

	/// Performance dimension label.
	pub Dimension: String,

	/// Value unit (`milliseconds` or `bytes`).
	pub Unit: String,

	/// Baseline sample values.
	pub Baseline: Vec<u64>,

	/// Measured sample values.
	pub Measured: Vec<u64>,

	/// Relative verdict and ratio details.
	pub Evaluation: Evaluation,
}

/// One structured `land.performance.report/1` document.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
	/// Report schema tag (`REPORT_SCHEMA`).
	pub Schema: String,

	/// Baseline samples.
	pub Baseline: Vec<Sample>,

	/// Measured samples.
	pub Measured: Vec<Sample>,

	/// Per-benchmark relative evaluations.
	pub Evaluations: Vec<Evaluation_Row>,
}

impl Report {
	/// Build one report from baseline samples, measured samples and rows.
	pub fn New(
		Baseline: Vec<Sample>,

		Measured: Vec<Sample>,

		Evaluations: Vec<Evaluation_Row>,
	) -> Self {
		Report {
			Schema: REPORT_SCHEMA.to_string(),

			Baseline,

			Measured,

			Evaluations,
		}
	}

	/// Rows whose relative verdict is a meaningful regression.
	pub fn Regressions(&self) -> Vec<&Evaluation_Row> {
		self.Evaluations
			.iter()
			.filter(|Each| Each.Evaluation.Is_Regression())
			.collect()
	}

	/// Overall verdict: `Regressed` when any row regressed, `Improved` when at
	/// least one row improved and none regressed, otherwise `Within`.
	pub fn Overall_Verdict(&self) -> Verdict {
		if self.Evaluations.iter().any(|Each| Each.Evaluation.Is_Regression()) {
			return Verdict::Regressed;
		}

		if self
			.Evaluations
			.iter()
			.any(|Each| Each.Evaluation.Verdict == Verdict::Improved)
		{
			return Verdict::Improved;
		}

		Verdict::Within
	}

	/// Render the report as deterministic pretty JSON with a trailing newline.
	pub fn Render_JSON(&self) -> String {
		let mut Text =
			serde_json::to_string_pretty(self).unwrap_or_else(|_| {
				String::from("{\"Schema\":\"land.performance.report/1\"}")
			});

		Text.push('\n');

		Text
	}

	/// Parse one report and verify its schema tag.
	pub fn Parse_JSON(Text: &str) -> Result<Self, String> {
		let Report: Report = serde_json::from_str(Text)
			.map_err(|Cause| format!("performance report: {Cause}"))?;

		if Report.Schema.as_str() != REPORT_SCHEMA {
			return Err(format!(
				"performance report schema `{}` is not `{REPORT_SCHEMA}`",
				Report.Schema
			));
		}

		Ok(Report)
	}

	/// Write the report atomically through the shared file owner.
	pub fn Write(&self, At: &std::path::Path) -> Result<(), String> {
		crate::File::Writes::WriteAtomic::Fn(At, &self.Render_JSON())
	}

	/// Read and parse one report through the shared file owner.
	pub fn Read(At: &std::path::Path) -> Result<Self, String> {
		let Text = crate::File::Reads::Read::Fn(At)?;

		Self::Parse_JSON(&Text)
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Evaluate_Relative_Budget_Verdicts_And_Incomparable_Zero_Baseline() {
		let Policy = Policy::default();

		assert_eq!(Policy.Evaluate(100, 100).Verdict, Verdict::Within);

		assert_eq!(Policy.Evaluate(100, 114).Verdict, Verdict::Within);

		assert_eq!(Policy.Evaluate(100, 116).Verdict, Verdict::Regressed);

		assert_eq!(Policy.Evaluate(100, 86).Verdict, Verdict::Within);

		assert_eq!(Policy.Evaluate(100, 84).Verdict, Verdict::Improved);

		assert_eq!(Policy.Evaluate(0, 0).Verdict, Verdict::Within);

		assert_eq!(Policy.Evaluate(0, 1).Verdict, Verdict::Incomparable);
	}

	#[test]
	fn Ratio_Uses_Basis_Points_Without_Overflow() {
		assert_eq!(Ratio_Basis_Points(100, 125), Some(12_500));

		assert_eq!(Ratio_Basis_Points(4, 1), Some(2_500));

		assert_eq!(Ratio_Basis_Points(0, 1), None);

		assert_eq!(Ratio_Basis_Points(u64::MAX, u64::MAX), Some(10_000));
	}

	#[test]
	fn Samples_Require_Minimum_And_Compare_Medians() {
		let Policy = Policy::New(1_000, 1_000, 3);

		assert_eq!(
			Policy.Evaluate_Samples(&[100, 101], &[100, 101, 102]).Verdict,
			Verdict::Incomparable
		);

		assert_eq!(
			Policy.Evaluate_Samples(&[100, 100, 100], &[101, 101, 101]).Verdict,
			Verdict::Within
		);

		assert_eq!(
			Policy.Evaluate_Samples(&[100, 100, 100], &[120, 120, 120]).Verdict,
			Verdict::Regressed
		);

		assert_eq!(Median(&[4, 1, 3]), Some(3));

		assert_eq!(Median(&[1, 2, 3, 4]), Some(2));
	}

	#[test]
	fn Keep_Verdict_Labels_Unique_And_Round_Trip_Through_Wire_Form() {
		let mut Labels = std::collections::BTreeSet::new();

		for Verdict in [
			Verdict::Improved,
			Verdict::Within,
			Verdict::Regressed,
			Verdict::Incomparable,
		] {
			assert!(Labels.insert(Verdict.As_Str()));

			let JSON =
				serde_json::to_string(&Verdict).expect("serialize verdict");

			assert_eq!(
				serde_json::from_str::<Verdict>(&JSON)
					.expect("deserialize verdict"),
				Verdict
			);
		}
	}

	/// Contract law rows: budget coverage monotonicity and the closed status
	/// family.
	#[test]
	fn Emit_Held_Law_Rows_For_Coverage_Monotonicity_And_Closed_Families() {
		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Coverage_Monotonicity(
			Carrier::ContainerCount::New(3),
			Carrier::ContainerCount::New(4),
			Carrier::ContainerCount::New(8),
			"budget coverage is monotone over required measurements",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use serde::Deserialize;
