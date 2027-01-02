//! # Carrier::Mirror::Container::Measurement: mirror rows for Interface/Container/Measurement.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Measurement.ts`.
//! - `ContainerDimension` labels come from `Carrier::ContainerDimension::ALL`
//!   `As_Str`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Measurement.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Measurement.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Measurement: Container is the single unit of measurement.
 *
 * @module Interface/Container/Measurement
 *
 * ## Contract
 *
 * - 1 Container = 1 C (ContainerUnit "C"); every quantity is Container-typed:
 *   ContainerCount, ContainerWeight, ContainerQuantity<Dimension>, ContainerRatio,
 *   ContainerRate, ContainerScore, ContainerMeasure, ContainerRange, ContainerDelta,
 *   ContainerSample, ContainerSeries, ContainerHistogram, ContainerDistribution.
 * - ContainerDimension is the closed dimension family (Count, Weight, Coverage,
 *   Fulfillment, Impact, Progress, Capacity, Budget, Quota, Cost, Score, Rate,
 *   Span, Delta); count and weight are distinct branded numbers and never mix
 *   without an explicit conversion.
 * - ContainerMeasure is the canonical Measure slot payload (Unit, Count, Weight,
 *   Coverage, Fulfillment, SupportScore, Disabled); MeasureFields is deleted and
 *   has no TS alias.
 * - Coverage = Covered Containers / Required Containers; Fulfillment = Fulfilled
 *   Containers / Required Containers; Progress = Done Containers / Total Containers.
 *
 * ## Limits
 *
 * - Value constructors live in Function/Container.ts; this module is type-only.
 */"#,
		Imports: vec![],
		Declarations: vec![
			Declare_Ambient("ContainerCountBrand", Named("unique symbol")),
			Declare_Ambient("ContainerWeightBrand", Named("unique symbol")),
			Declare_Alias("ContainerUnit", "/** The single unit of measurement: one Container is one C. */", vec![], Literal("C")),
			Declare_Alias(
				"ContainerCount",
				"/** Non-negative whole Container count (1 C per Container). */",
				vec![],
				Named("number & { readonly [ContainerCountBrand]: \"ContainerCount\"; }"),
			),
			Declare_Alias(
				"ContainerWeight",
				"/** Non-negative Container weight. */",
				vec![],
				Named("number & { readonly [ContainerWeightBrand]: \"ContainerWeight\"; }"),
			),
			Declare_Family(
				"ContainerDimension",
				"/** Closed measurement dimension family. */",
				"/** Closed ContainerDimension labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"ContainerRatio",
				"/** Typed ratio of two Container counts. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Numerator", Named("ContainerCount")),
					Bare_Property("Denominator", Named("ContainerCount")),
				],
			),
			Declare_Interface(
				"ContainerQuantity",
				"/** Typed quantity in one closed dimension (count + weight). */",
				vec![Param("Dimension", Some(Named("ContainerDimension")), Some(Literal("Count")))],
				vec![],
				vec![
					Bare_Property("Dimension", Named("Dimension")),
					Bare_Property("Count", Named("ContainerCount")),
					Bare_Property("Weight", Named("ContainerWeight")),
				],
			),
			Declare_Interface(
				"ContainerRange",
				"/** Inclusive-start, exclusive-end Container range/span/window. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Start", Named("ContainerCount")),
					Bare_Property("End", Named("ContainerCount")),
				],
			),
			Declare_Interface(
				"ContainerDelta",
				"/** Typed delta over Containers. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Added", Named("ContainerCount")),
					Bare_Property("Removed", Named("ContainerCount")),
					Bare_Property("Changed", Named("ContainerCount")),
				],
			),
			Declare_Interface(
				"ContainerRate",
				"/** Typed rate: count over a Container span. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Count", Named("ContainerCount")),
					Bare_Property("Span", Named("ContainerRange")),
				],
			),
			Declare_Interface(
				"ContainerScore",
				"/** Typed weighted Container score (0..=100). */",
				vec![],
				vec![],
				vec![
					Bare_Property("Score", Named("number")),
					Bare_Property("Weight", Named("ContainerWeight")),
				],
			),
			Declare_Interface(
				"ContainerMeasure",
				"/** Canonical typed Measure slot payload: unit, count, weight, coverage, fulfillment, support score, disabled. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Unit", Named("ContainerUnit")),
					Bare_Property("Count", Named("ContainerCount")),
					Bare_Property("Weight", Named("ContainerWeight")),
					Bare_Property("Coverage", Named("ContainerRatio")),
					Bare_Property("Fulfillment", Named("ContainerRatio")),
					Bare_Property("SupportScore", Named("ContainerScore")),
					Bare_Property("Disabled", Named("ContainerCount")),
				],
			),
			Declare_Interface(
				"ContainerSample",
				"/** Typed measurement sample for one dimension. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Dimension", Named("ContainerDimension")),
					Bare_Property("Value", Named("ContainerCount")),
					Bare_Property("Weight", Named("ContainerWeight")),
				],
			),
			Declare_Interface(
				"ContainerSeries",
				"/** Typed series of samples for one dimension. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Dimension", Named("ContainerDimension")),
					Bare_Property("Samples", Readonly_Array(Named("ContainerSample"))),
				],
			),
			Declare_Interface(
				"ContainerHistogram",
				"/** Typed histogram over Container ranges. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Dimension", Named("ContainerDimension")),
					Bare_Property("Buckets", Readonly_Array(Named("ContainerRange"))),
					Bare_Property("Counts", Readonly_Array(Named("ContainerCount"))),
				],
			),
			Declare_Interface(
				"ContainerDistribution",
				"/** Typed distribution over Container dimensions. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Dimension", Named("ContainerDimension")),
					Bare_Property("Histogram", Named("ContainerHistogram")),
				],
			),
		],
	}
}

/// Closed dimension labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::ContainerDimension::ALL.iter().map(|Each| Each.As_Str()).collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Ambient, Declare_Family, Declare_Interface, Family_Style, Literal, Named, Param, Readonly_Array};
