//! # LibraryStore::Derived::Alembic: alembic flow and benchmark report rows in redb
//!
//! ## Contract
//!
//! - `Rows(Register, Source_Digest)` projects the canonical
//!   `Carrier::AlembicRegister` (built by
//!   `Carrier::AlembicModel::Seed_Register()` or any register) into typed
//!   `Store::Derived::Row::DerivedRowType` rows: one
//!   `Kind::DerivedKindEnum::AlembicFlow` row per flow keyed by `FlowID` and
//!   one `Kind::DerivedKindEnum::AlembicBenchmarkReport` row keyed by
//!   `ReportID` from `Register.To_Benchmark_Report()`. Every value is a typed
//!   Text/Flag/Unsigned/ TextList slot declared in `Derived::Schema::All`;
//!   nested reuse links use the lossless length-prefixed
//!   `Encode_Relation`/`Decode_Relation` encoding of the typed
//!   `TypeRelationRow::Struct` row, so no hand column is ever parsed by
//!   delimiter guessing.
//! - `Flow_From_Row`/`Report_From_Row`/`Register_From_Rows`/`Report_From_Rows`
//!   rebuild the canonical `AlembicRegister` and `AlembicBenchmarkReport` from
//!   published rows; `Read(Store_Path)` and `Read_Report(Store_Path)` read the
//!   derived tables through `Store::Derived::Read::Fn` and decode them, so a
//!   publish/read round trip of `Seed_Register()` equals the seed register.
//! - `Publish(Store_Path, Register)` validates every row through
//!   `Store::Derived::Publish::Fn` (declared schema, duplicate keys, LTF1
//!   codec, canonical row digest and metadata sealing).
//! - The benchmark report row stores the canonical measure inputs (weight,
//!   covered, fulfilled, disabled) plus the typed ratios and counts; `Measure`
//!   is reconstructed from the same `ContainerMeasure` algebra, so no
//!   floating-point column is stored.
//!
//! ## Limits
//!
//! - Projection and transport only; the Alembic register algebra, benchmark and
//!   laws live in `Carrier::AlembicModel`, and the generation/publish verb is
//!   `Maintain.Codegen.Alembic`.

/// Producer provenance stamped on every alembic derived row.
pub const Provenance: &str = "Maintain.Codegen.Alembic";

/// Builds the derived rows of one alembic register: one AlembicFlow row per
/// flow keyed by FlowID plus the one AlembicBenchmarkReport row keyed by
/// ReportID.
pub fn Rows(
	Register: &Carrier::AlembicRegister,

	Source_Digest: &str,
) -> Vec<Row::DerivedRowType> {
	let mut Out: Vec<Row::DerivedRowType> = Register
		.Flows()
		.into_iter()
		.map(|Flow| Flow_Row(Flow, Source_Digest))
		.collect();

	Out.push(Report_Row(&Register.To_Benchmark_Report(), Source_Digest));

	Out
}

/// Publish the alembic flow and benchmark report rows through
/// `Store::Derived::Publish::Fn`.
pub fn Publish(
	Store_Path: &Path,

	Register: &Carrier::AlembicRegister,
) -> Result<usize, String> {
	crate::Derived::Publish::Fn(Store_Path, &Rows(Register, ""))
}

/// Read the published AlembicFlow rows and rebuild the canonical register.
pub fn Read(Store_Path: &Path) -> Result<Carrier::AlembicRegister, String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::AlembicFlow,
	)?;

	Register_From_Rows(&Stored)
}

/// Read the published AlembicBenchmarkReport row.
pub fn Read_Report(
	Store_Path: &Path,
) -> Result<Carrier::AlembicBenchmarkReport, String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::AlembicBenchmarkReport,
	)?;

	Report_From_Rows(&Stored)?.ok_or_else(|| {
		String::from("alembic-benchmark-report: no report row is published")
	})
}

/// Project one alembic flow Container to its typed derived row.
pub fn Flow_Row(
	Flow: &Carrier::AlembicFlow,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	let Body = &Flow.Body;

	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::AlembicFlow,

		Key: Body.FlowID.clone(),

		Values: vec![
			Text("FlowID", &Body.FlowID),
			Text("Name", &Body.Name),
			Text("Transformation", Body.Transformation.As_Str()),
			List("Touched", Body.Touched.clone()),
			Text("Source", &Body.Source),
			Text("Target", &Body.Target),
			Text("CanonicalRestatement", &Body.CanonicalRestatement),
			Text("Generalized", &Body.Generalized),
			List(
				"ReuseLinks",
				Body.ReuseLinks.iter().map(Encode_Relation).collect(),
			),
			Text("Witness", &Body.Witness),
			Flag("Preserved", Body.Preserved),
			Unsigned("TravelNumerator", Body.Travel.Numerator.0),
			Unsigned("TravelDenominator", Body.Travel.Denominator.0),
			Unsigned(
				"GeneticDistanceNumerator",
				Body.GeneticDistance.Numerator.0,
			),
			Unsigned(
				"GeneticDistanceDenominator",
				Body.GeneticDistance.Denominator.0,
			),
			List("Consolidations", Body.Consolidations.clone()),
			List("Deletions", Body.Deletions.clone()),
			Text("Owner", &Body.Owner),
			List("FollowUps", Body.FollowUps.clone()),
			Text("State", Body.State.As_Str()),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one alembic benchmark report Container to its typed derived row.
pub fn Report_Row(
	Report: &Carrier::AlembicBenchmarkReport,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	let Body = &Report.Body;

	let Benchmark = &Body.Benchmark;

	let Measure = &Benchmark.Measure;

	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::AlembicBenchmarkReport,

		Key: Body.ReportID.clone(),

		Values: vec![
			Text("ReportID", &Body.ReportID),
			Text("Owner", &Body.Owner),
			Text("Evidence", &Body.Evidence),
			Text("State", Body.State.As_Str()),
			Unsigned("Flows", Benchmark.Flows.0),
			Unsigned("TravelNumerator", Benchmark.Travel.Numerator.0),
			Unsigned("TravelDenominator", Benchmark.Travel.Denominator.0),
			Unsigned(
				"GeneticDistanceNumerator",
				Benchmark.GeneticDistance.Numerator.0,
			),
			Unsigned(
				"GeneticDistanceDenominator",
				Benchmark.GeneticDistance.Denominator.0,
			),
			Unsigned("ReuseNumerator", Benchmark.Reuse.Numerator.0),
			Unsigned("ReuseDenominator", Benchmark.Reuse.Denominator.0),
			Unsigned("Consolidations", Benchmark.Consolidations.0),
			Unsigned("Deletions", Benchmark.Deletions.0),
			Flag("Complete", Benchmark.Complete),
			Unsigned("MeasureWeight", Measure.Weight.0),
			Unsigned("MeasureCovered", Measure.Coverage.Numerator.0),
			Unsigned("MeasureFulfilled", Measure.Fulfillment.Numerator.0),
			Unsigned("MeasureDisabled", Measure.Disabled.0),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Rebuild one alembic flow Container from its typed derived row.
pub fn Flow_From_Row(
	Row: &Row::DerivedRowType,
) -> Result<Carrier::AlembicFlow, String> {
	if Row.Kind != Kind::DerivedKindEnum::AlembicFlow {
		return Err(format!(
			"alembic-flow: derived row `{}` belongs to kind `{}`",
			Row.Key,
			Row.Kind.Name()
		));
	}

	let FlowID = Row.Column_Text("FlowID");

	if FlowID.is_empty() {
		return Err(format!(
			"alembic-flow: derived row `{}` has no FlowID",
			Row.Key
		));
	}

	if FlowID != Row.Key {
		return Err(format!(
			"alembic-flow: derived row `{}` carries FlowID `{FlowID}`",
			Row.Key
		));
	}

	let Transformation_Text = Row.Column_Text("Transformation");

	let Transformation = Carrier::AlembicTransformation::Enum::From_Str(
		&Transformation_Text,
	)
	.ok_or_else(|| {
		format!(
			"alembic-flow: row `{}` has unknown Transformation `{Transformation_Text}`",
			Row.Key
		)
	})?;

	let State_Text = Row.Column_Text("State");

	let State = Carrier::NoticeStatus::Enum::From_Str(&State_Text).ok_or_else(
		|| {
			format!(
				"alembic-flow: row `{}` has unknown State `{State_Text}`",
				Row.Key
			)
		},
	)?;

	let Preserved = Row.Column_Flag("Preserved").ok_or_else(|| {
		format!("alembic-flow: row `{}` has no Preserved flag", Row.Key)
	})?;

	let mut ReuseLinks: Vec<
		Carrier::Ontology::Relations::TypeRelationRow::Struct,
	> = Vec::new();

	for Each in Row.Column_List("ReuseLinks") {
		ReuseLinks.push(Decode_Relation(&Each)?);
	}

	let ID = FlowID.clone();

	let Body = Carrier::AlembicFlowFields::Struct {
		FlowID,

		Name: Row.Column_Text("Name"),

		Transformation,

		Touched: Row.Column_List("Touched"),

		Source: Row.Column_Text("Source"),

		Target: Row.Column_Text("Target"),

		CanonicalRestatement: Row.Column_Text("CanonicalRestatement"),

		Generalized: Row.Column_Text("Generalized"),

		ReuseLinks,

		Witness: Row.Column_Text("Witness"),

		Preserved,

		Travel: Ratio(Row, "TravelNumerator", "TravelDenominator"),

		GeneticDistance: Ratio(
			Row,
			"GeneticDistanceNumerator",
			"GeneticDistanceDenominator",
		),

		Consolidations: Row.Column_List("Consolidations"),

		Deletions: Row.Column_List("Deletions"),

		Owner: Row.Column_Text("Owner"),

		FollowUps: Row.Column_List("FollowUps"),

		State,
	};

	Ok(Carrier::AlembicFlow::From_Body(ID, Body))
}

/// Rebuild the canonical register from published AlembicFlow rows.
pub fn Register_From_Rows(
	Rows: &[Row::DerivedRowType],
) -> Result<Carrier::AlembicRegister, String> {
	let mut Register = Carrier::AlembicRegister::New();

	for Row in Rows {
		Register.Register(Flow_From_Row(Row)?);
	}

	Ok(Register)
}

/// Rebuild the one benchmark report Container from its typed derived row.
pub fn Report_From_Row(
	Row: &Row::DerivedRowType,
) -> Result<Carrier::AlembicBenchmarkReport, String> {
	if Row.Kind != Kind::DerivedKindEnum::AlembicBenchmarkReport {
		return Err(format!(
			"alembic-benchmark-report: derived row `{}` belongs to kind `{}`",
			Row.Key,
			Row.Kind.Name()
		));
	}

	let ReportID = Row.Column_Text("ReportID");

	if ReportID.is_empty() {
		return Err(format!(
			"alembic-benchmark-report: derived row `{}` has no ReportID",
			Row.Key
		));
	}

	if ReportID != Row.Key {
		return Err(format!(
			"alembic-benchmark-report: derived row `{}` carries ReportID `{ReportID}`",
			Row.Key
		));
	}

	let State_Text = Row.Column_Text("State");

	let State = Carrier::NoticeStatus::Enum::From_Str(&State_Text).ok_or_else(
		|| {
			format!(
				"alembic-benchmark-report: row `{}` has unknown State `{State_Text}`",
				Row.Key
			)
		},
	)?;

	let Complete = Row.Column_Flag("Complete").ok_or_else(|| {
		format!(
			"alembic-benchmark-report: row `{}` has no Complete flag",
			Row.Key
		)
	})?;

	let Flows =
		Carrier::ContainerCount::New(Row.Column_Unsigned("Flows") as u64);

	let Travel = Ratio(Row, "TravelNumerator", "TravelDenominator");

	let GeneticDistance =
		Ratio(Row, "GeneticDistanceNumerator", "GeneticDistanceDenominator");

	let Reuse = Ratio(Row, "ReuseNumerator", "ReuseDenominator");

	let Weight = Carrier::ContainerWeight::New(
		Row.Column_Unsigned("MeasureWeight") as u64,
	);

	let Covered = Carrier::ContainerCount::New(
		Row.Column_Unsigned("MeasureCovered") as u64,
	);

	let Fulfilled = Carrier::ContainerCount::New(
		Row.Column_Unsigned("MeasureFulfilled") as u64,
	);

	let Disabled = Carrier::ContainerCount::New(
		Row.Column_Unsigned("MeasureDisabled") as u64,
	);

	let Score = (Travel.Ratio() * (1.0 - GeneticDistance.Ratio()) * 100.0)
		.clamp(0.0, 100.0);

	let Measure = Carrier::ContainerMeasure {
		Unit: Carrier::ContainerUnit,

		Count: Flows,

		Weight,

		Coverage: Carrier::ContainerRatio::Coverage(Covered, Flows),

		Fulfillment: Carrier::ContainerRatio::Fulfillment(Fulfilled, Flows),

		Support_Score: Carrier::ContainerScore::New(Score, Weight),

		Disabled,
	};

	let Benchmark = Carrier::AlembicBenchmark {
		Flows,

		Travel,

		GeneticDistance,

		Reuse,

		Consolidations: Carrier::ContainerCount::New(
			Row.Column_Unsigned("Consolidations") as u64,
		),

		Deletions: Carrier::ContainerCount::New(
			Row.Column_Unsigned("Deletions") as u64,
		),

		Measure,

		Complete,
	};

	let ID = ReportID.clone();

	let Body = Carrier::AlembicBenchmarkReportRow::Struct {
		ReportID,

		Owner: Row.Column_Text("Owner"),

		Benchmark,

		Evidence: Row.Column_Text("Evidence"),

		State,
	};

	Ok(Carrier::AlembicBenchmarkReport::From_Body(ID, Body))
}

/// Rebuild the one benchmark report row from published AlembicBenchmarkReport
/// rows.
pub fn Report_From_Rows(
	Rows: &[Row::DerivedRowType],
) -> Result<Option<Carrier::AlembicBenchmarkReport>, String> {
	let mut Report: Option<Carrier::AlembicBenchmarkReport> = None;

	for Row in Rows {
		if Report.is_some() {
			return Err(format!(
				"alembic-benchmark-report: more than one report row, at `{}`",
				Row.Key
			));
		}

		Report = Some(Report_From_Row(Row)?);
	}

	Ok(Report)
}

/// Lossless length-prefixed encoding of one typed reuse relation row (`Source`,
/// `Target`, `Relation`, `Label`, `Role`, `Cardinality`, `Required`), safe for
/// arbitrary label text through the shared `Derived::TextRow` owner.
pub fn Encode_Relation(
	Relation: &Carrier::Ontology::Relations::TypeRelationRow::Struct,
) -> String {
	let Cardinality = Relation.Cardinality.to_string();

	let Required = if Relation.Required { "1" } else { "0" };

	TextRow::Encode(&[
		Relation.Source.as_str(),
		Relation.Target.as_str(),
		Relation.Relation.As_Str(),
		Relation.Label.as_str(),
		Relation.Role.As_Str(),
		Cardinality.as_str(),
		Required,
	])
}

/// Decodes one length-prefixed reuse relation row produced by
/// `Encode_Relation`.
pub fn Decode_Relation(
	Text: &str,
) -> Result<Carrier::Ontology::Relations::TypeRelationRow::Struct, String> {
	let Fields = TextRow::Decode(Text, 7)
		.map_err(|Why| format!("alembic-relation: {Why}"))?;

	let Relation = Carrier::RelationKind::Enum::From_Str(&Fields[2])
		.ok_or_else(|| {
			format!("alembic-relation: unknown relation `{}`", Fields[2])
		})?;

	let Role = Carrier::Ontology::TypeRole::Enum::From_Str(&Fields[4])
		.ok_or_else(|| {
			format!("alembic-relation: unknown role `{}`", Fields[4])
		})?;

	let Cardinality: u32 = Fields[5].parse().map_err(|_| {
		format!("alembic-relation: invalid cardinality `{}`", Fields[5])
	})?;

	let Required = match Fields[6].as_str() {
		"1" => true,

		"0" => false,

		Other => {
			return Err(format!(
				"alembic-relation: invalid required flag `{Other}`"
			));
		},
	};

	Ok(Carrier::Ontology::Relations::TypeRelationRow::Struct {
		Source: Fields[0].clone(),
		Target: Fields[1].clone(),
		Relation,
		Label: Fields[3].clone(),
		Role,
		Cardinality,
		Required,
	})
}

fn Ratio(
	Stored: &Row::DerivedRowType,

	Numerator: &str,

	Denominator: &str,
) -> Carrier::ContainerRatio {
	Carrier::ContainerRatio::New(
		Carrier::ContainerCount::New(Stored.Column_Unsigned(Numerator) as u64),
		Carrier::ContainerCount::New(Stored.Column_Unsigned(Denominator) as u64),
	)
}

fn Text(Name: &str, Content: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Content.to_string()),
	}
}

fn Flag(Name: &str, On: bool) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Flag(On),
	}
}

fn Unsigned(Name: &str, Number: u64) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Unsigned(Number),
	}
}

fn List(Name: &str, Items: Vec<String>) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::TextList(Items),
	}
}

use std::path::Path;

use super::{Column, Kind, Row, TextRow, Value};
