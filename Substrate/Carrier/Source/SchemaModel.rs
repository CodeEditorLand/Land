//! # Carrier::SchemaModel: expanded generic Container kinds, typed row payloads and measurement rows
//!
//! ## Contract
//!
//! - Typed row payloads are shared canonical bodies (no stringly bags):
//!   `MeasurementRowFields`, `InstrumentRowFields`, `OperationRowFields`,
//!   `BoundaryRowFields`, `RuntimeRowFields`, `CollectionRowFields`.
//! - Measurement rows (all Body = MeasurementRowFields::Struct, Dimension
//!   closed): ContainerMeasurement, ContainerCoverage, ContainerFulfillment,
//!   ContainerImpact, ContainerProgress, ContainerCapacity, ContainerBudget,
//!   ContainerQuota, ContainerCost, ContainerScoreRow, ContainerMetric,
//!   ContainerRateRow, ContainerReport, ContainerCoverageReport,
//!   ContainerFulfillmentReport, ContainerImpactReport, ContainerScoreboard,
//!   ContainerLedger, ContainerJournal, ContainerSnapshot, ContainerBaseline,
//!   ContainerRatchet.
//! - Instrument rows: ContainerInstrument, ContainerCounter, ContainerGauge,
//!   ContainerMeter, ContainerProbe.
//! - Operation rows: ContainerTask, ContainerJob, ContainerBatch,
//!   ContainerWave, ContainerPlan, ContainerStage, ContainerStep,
//!   ContainerCheck, ContainerGate, ContainerTest, ContainerFixture,
//!   ContainerScenario, ContainerCertificate, ContainerEvidence,
//!   ContainerFinding, ContainerDiagnostic.
//! - Boundary rows: ContainerBoundary, ContainerPort, ContainerProtocol,
//!   ContainerEndpoint, ContainerAdapter, ContainerBridge, ContainerWire,
//!   ContainerEnvelope, ContainerFrame, ContainerPacket, ContainerCodec.
//! - Runtime rows: ContainerProcess, ContainerWorker, ContainerRuntime,
//!   ContainerHost, ContainerSandbox, ContainerEnvironment, ContainerSession,
//!   ContainerScope.
//! - Collection rows: ContainerSet, ContainerList, ContainerMap,
//!   ContainerTable, ContainerQueue, ContainerStore, ContainerIndex,
//!   ContainerCache, ContainerRegistry, ContainerPipeline, ContainerChannel,
//!   ContainerRoute, ContainerDelivery, ContainerFacet, ContainerLink,
//!   ContainerSlot, ContainerCell, ContainerEntry, ContainerMember,
//!   ContainerChild, ContainerParent, ContainerRoot.
//! - Kind aliases: NestKind = ContainerKind, UniverseKind = UniverseSubject,
//!   AtomKind with AtomContainer = Container<AtomKind> (Body = Atom),
//!   PlaceholderRow = Placeholder.
//! - Domain concerns (Security, Delivery, Performance, Compatibility,
//!   Observation, Evidence, Process, Composition, Knowledge, Buffer, Session,
//!   Environment, Extension, Presentation, Localization, Conflict, Feature)
//!   stay Facet domains in `NoticeFacet::Enum`; no duplicate core slots are
//!   added.
//!
//! ## Limits
//!
//! - Row kinds and typed payloads only; persistence, derivation and gates stay
//!   with Store::Derived and Maintain owners.

/// Builds one typed Container row Kind and its alias from a shared typed body.
macro_rules! Define_Container_Row {

	($Kind:ident, $Label:expr, $Body:ty, $Alias:ident $(, $Validate:path)?) => {
		$crate::Define_Container_Kind!($Kind, $Label, $Body $(, $Validate)?);

		/// Typed Container row alias.
		pub type $Alias = $crate::Container<$Kind>;
	};
}

/// Typed measurement row payload shared by every measurement Container row.
pub mod MeasurementRowFields {
	/// One typed measurement row payload (unit, closed dimension, count,
	/// weight, ratio, score, span, delta).
	#[derive(
		Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize,
	)]
	pub struct Struct {
		/// Single Container unit (1 C).
		pub Unit: super::super::ContainerUnit,
		/// Closed measurement dimension.
		pub Dimension: super::super::ContainerDimension::Enum,
		/// Container count.
		pub Count: super::super::ContainerCount,
		/// Container weight.
		pub Weight: super::super::ContainerWeight,
		/// Container ratio (coverage/fulfillment/progress/score ratio).
		pub Ratio: super::super::ContainerRatio,
		/// Used Container slots/entries/allowance units (Capacity/Budget/Quota
		/// rows).
		pub Used: super::super::ContainerCount,
		/// Allowed Container slots/entries/allowance units
		/// (Capacity/Budget/Quota rows).
		pub Allowance: super::super::ContainerCount,
		/// Weighted score.
		pub Score: super::super::ContainerScore,
		/// Container span.
		pub Span: super::super::ContainerRange,
		/// Container delta.
		pub Delta: super::super::ContainerDelta,
	}
	impl Eq for Struct {}
	impl Struct {
		/// Empty measurement row payload.
		pub fn New() -> Self { Self::default() }
		/// Projects a measurement row payload from the typed ContainerMeasure
		/// value.
		pub fn From_Measure(Measure: &super::super::ContainerMeasure) -> Self {
			Self {
				Unit: Measure.Unit,
				Dimension: super::super::ContainerDimension::Enum::Count,
				Count: Measure.Count,
				Weight: Measure.Weight,
				Ratio: Measure.Coverage,
				Used: super::super::ContainerCount::Zero(),
				Allowance: super::super::ContainerCount::Zero(),
				Score: Measure.Support_Score,
				Span: super::super::ContainerRange::New(
					super::super::ContainerCount::Zero(),
					Measure.Count,
				),
				Delta: super::super::ContainerDelta::default(),
			}
		}
		/// Projects the typed ContainerMeasure value from a measurement row
		/// payload.
		pub fn To_Measure(&self) -> super::super::ContainerMeasure {
			super::super::ContainerMeasure {
				Unit: self.Unit,
				Count: self.Count,
				Weight: self.Weight,
				Coverage: self.Ratio,
				Fulfillment: super::super::ContainerRatio::default(),
				Support_Score: self.Score,
				Disabled: super::super::ContainerCount::Zero(),
			}
		}
		/// Validates the canonical measurement algebra laws for this row.
		pub fn Validate(&self) -> Result<(), String> {
			crate::Validate_Measurement_Algebra(self)
				.map_err(|Why| Why.to_string())
		}
	}
}
/// Validates one measurement row payload.
pub fn Validate_Measurement_Row(
	Body: &MeasurementRowFields::Struct,
) -> Result<(), String> {
	Body.Validate()
}

/// Typed instrument row payload (counter/gauge/meter/probe/instrument).
pub mod InstrumentRowFields {
	/// One typed instrument row payload.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Instrument name.
		pub Name: String,
		/// Instrument kind label.
		pub Kind: String,
		/// Closed measurement dimension.
		pub Dimension: super::super::ContainerDimension::Enum,
		/// Lifecycle status.
		pub State: super::super::NoticeStatus::Enum,
		/// Observed count.
		pub Count: super::super::ContainerCount,
		/// Observed weight.
		pub Weight: super::super::ContainerWeight,
		/// Threshold count.
		pub Threshold: super::super::ContainerCount,
		/// Provenance label.
		pub Provenance: String,
	}
}
/// Validates one instrument row payload.
pub fn Validate_Instrument_Row(
	Body: &InstrumentRowFields::Struct,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("instrument: name must not be empty"));
	}
	Ok(())
}

/// Typed operation row payload
/// (task/job/batch/wave/plan/stage/step/check/gate/test/fixture/scenario/
/// certificate/evidence/finding/diagnostic).
pub mod OperationRowFields {
	/// One typed operation row payload.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Operation name.
		pub Name: String,
		/// Operation kind label.
		pub Kind: String,
		/// Lifecycle status.
		pub State: super::super::NoticeStatus::Enum,
		/// Owning plane/owner.
		pub Owner: String,
		/// Target container identity.
		pub Target: String,
		/// Operation count.
		pub Count: super::super::ContainerCount,
		/// Operation weight.
		pub Weight: super::super::ContainerWeight,
		/// Provenance label.
		pub Provenance: String,
	}
}
/// Validates one operation row payload.
pub fn Validate_Operation_Row(
	Body: &OperationRowFields::Struct,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("operation: name must not be empty"));
	}
	Ok(())
}

/// Typed boundary row payload
/// (boundary/port/protocol/endpoint/adapter/bridge/wire/envelope/frame/packet/
/// codec).
pub mod BoundaryRowFields {
	/// One typed boundary row payload.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Boundary name.
		pub Name: String,
		/// Boundary kind label.
		pub Kind: String,
		/// Direction label.
		pub Direction: String,
		/// Protocol label.
		pub Protocol: String,
		/// Endpoint identity.
		pub Endpoint: String,
		/// Codec identity.
		pub Codec: String,
		/// Owning plane/owner.
		pub Owner: String,
	}
}
/// Validates one boundary row payload.
pub fn Validate_Boundary_Row(
	Body: &BoundaryRowFields::Struct,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("boundary: name must not be empty"));
	}
	Ok(())
}

/// Typed runtime row payload
/// (process/worker/runtime/host/sandbox/environment/session/scope).
pub mod RuntimeRowFields {
	/// One typed runtime row payload.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Runtime name.
		pub Name: String,
		/// Runtime kind label.
		pub Kind: String,
		/// Owning plane/owner.
		pub Owner: String,
		/// Lifecycle status.
		pub State: super::super::NoticeStatus::Enum,
		/// Platform/flavor label.
		pub Platform: String,
		/// Scope label.
		pub Scope: String,
		/// Provenance label.
		pub Provenance: String,
	}
}
/// Validates one runtime row payload.
pub fn Validate_Runtime_Row(
	Body: &RuntimeRowFields::Struct,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("runtime: name must not be empty"));
	}
	Ok(())
}

/// Typed collection row payload
/// (set/list/map/table/queue/store/index/cache/registry/pipeline/channel/route/
/// delivery/facet/link/slot/cell/entry/member/child/parent/root).
pub mod CollectionRowFields {
	/// One typed collection row payload.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Collection name.
		pub Name: String,
		/// Collection kind label.
		pub Kind: String,
		/// Owning plane/owner.
		pub Owner: String,
		/// Entry count.
		pub Count: super::super::ContainerCount,
		/// Capacity count.
		pub Capacity: super::super::ContainerCount,
		/// Backing/layout label.
		pub Backing: String,
		/// Version label.
		pub Version: String,
	}
}
/// Validates one collection row payload.
pub fn Validate_Collection_Row(
	Body: &CollectionRowFields::Struct,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("collection: name must not be empty"));
	}
	Ok(())
}

// --- Measurement rows (Body = MeasurementRowFields::Struct) ---
Define_Container_Row!(
	ContainerMeasurementKind,
	"ContainerMeasurement",
	MeasurementRowFields::Struct,
	ContainerMeasurement,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerCoverageKind,
	"ContainerCoverage",
	MeasurementRowFields::Struct,
	ContainerCoverage,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerFulfillmentKind,
	"ContainerFulfillment",
	MeasurementRowFields::Struct,
	ContainerFulfillment,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerImpactKind,
	"ContainerImpact",
	MeasurementRowFields::Struct,
	ContainerImpact,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerProgressKind,
	"ContainerProgress",
	MeasurementRowFields::Struct,
	ContainerProgress,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerCapacityKind,
	"ContainerCapacity",
	MeasurementRowFields::Struct,
	ContainerCapacity,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerBudgetKind,
	"ContainerBudget",
	MeasurementRowFields::Struct,
	ContainerBudget,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerQuotaKind,
	"ContainerQuota",
	MeasurementRowFields::Struct,
	ContainerQuota,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerCostKind,
	"ContainerCost",
	MeasurementRowFields::Struct,
	ContainerCost,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerScoreRowKind,
	"ContainerScoreRow",
	MeasurementRowFields::Struct,
	ContainerScoreRow,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerMetricKind,
	"ContainerMetric",
	MeasurementRowFields::Struct,
	ContainerMetric,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerRateRowKind,
	"ContainerRateRow",
	MeasurementRowFields::Struct,
	ContainerRateRow,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerReportKind,
	"ContainerReport",
	MeasurementRowFields::Struct,
	ContainerReport,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerCoverageReportKind,
	"ContainerCoverageReport",
	MeasurementRowFields::Struct,
	ContainerCoverageReport,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerFulfillmentReportKind,
	"ContainerFulfillmentReport",
	MeasurementRowFields::Struct,
	ContainerFulfillmentReport,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerImpactReportKind,
	"ContainerImpactReport",
	MeasurementRowFields::Struct,
	ContainerImpactReport,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerScoreboardKind,
	"ContainerScoreboard",
	MeasurementRowFields::Struct,
	ContainerScoreboard,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerLedgerKind,
	"ContainerLedger",
	MeasurementRowFields::Struct,
	ContainerLedger,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerJournalKind,
	"ContainerJournal",
	MeasurementRowFields::Struct,
	ContainerJournal,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerSnapshotKind,
	"ContainerSnapshot",
	MeasurementRowFields::Struct,
	ContainerSnapshot,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerBaselineKind,
	"ContainerBaseline",
	MeasurementRowFields::Struct,
	ContainerBaseline,
	Validate_Measurement_Row
);
Define_Container_Row!(
	ContainerRatchetKind,
	"ContainerRatchet",
	MeasurementRowFields::Struct,
	ContainerRatchet,
	Validate_Measurement_Row
);

// --- Instrument rows (Body = InstrumentRowFields::Struct) ---
Define_Container_Row!(
	ContainerInstrumentKind,
	"ContainerInstrument",
	InstrumentRowFields::Struct,
	ContainerInstrument,
	Validate_Instrument_Row
);
Define_Container_Row!(
	ContainerCounterKind,
	"ContainerCounter",
	InstrumentRowFields::Struct,
	ContainerCounter,
	Validate_Instrument_Row
);
Define_Container_Row!(
	ContainerGaugeKind,
	"ContainerGauge",
	InstrumentRowFields::Struct,
	ContainerGauge,
	Validate_Instrument_Row
);
Define_Container_Row!(
	ContainerMeterKind,
	"ContainerMeter",
	InstrumentRowFields::Struct,
	ContainerMeter,
	Validate_Instrument_Row
);
Define_Container_Row!(
	ContainerProbeKind,
	"ContainerProbe",
	InstrumentRowFields::Struct,
	ContainerProbe,
	Validate_Instrument_Row
);

// --- Operation rows (Body = OperationRowFields::Struct) ---
Define_Container_Row!(
	ContainerTaskKind,
	"ContainerTask",
	OperationRowFields::Struct,
	ContainerTask,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerJobKind,
	"ContainerJob",
	OperationRowFields::Struct,
	ContainerJob,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerBatchKind,
	"ContainerBatch",
	OperationRowFields::Struct,
	ContainerBatch,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerWaveKind,
	"ContainerWave",
	OperationRowFields::Struct,
	ContainerWave,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerPlanKind,
	"ContainerPlan",
	OperationRowFields::Struct,
	ContainerPlan,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerStageKind,
	"ContainerStage",
	OperationRowFields::Struct,
	ContainerStage,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerStepKind,
	"ContainerStep",
	OperationRowFields::Struct,
	ContainerStep,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerCheckKind,
	"ContainerCheck",
	OperationRowFields::Struct,
	ContainerCheck,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerGateKind,
	"ContainerGate",
	OperationRowFields::Struct,
	ContainerGate,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerTestKind,
	"ContainerTest",
	OperationRowFields::Struct,
	ContainerTest,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerFixtureKind,
	"ContainerFixture",
	OperationRowFields::Struct,
	ContainerFixture,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerScenarioKind,
	"ContainerScenario",
	OperationRowFields::Struct,
	ContainerScenario,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerCertificateKind,
	"ContainerCertificate",
	OperationRowFields::Struct,
	ContainerCertificate,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerEvidenceKind,
	"ContainerEvidence",
	OperationRowFields::Struct,
	ContainerEvidence,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerFindingKind,
	"ContainerFinding",
	OperationRowFields::Struct,
	ContainerFinding,
	Validate_Operation_Row
);
Define_Container_Row!(
	ContainerDiagnosticKind,
	"ContainerDiagnostic",
	OperationRowFields::Struct,
	ContainerDiagnostic,
	Validate_Operation_Row
);

// --- Boundary rows (Body = BoundaryRowFields::Struct) ---
Define_Container_Row!(
	ContainerBoundaryKind,
	"ContainerBoundary",
	BoundaryRowFields::Struct,
	ContainerBoundary,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerPortKind,
	"ContainerPort",
	BoundaryRowFields::Struct,
	ContainerPort,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerProtocolKind,
	"ContainerProtocol",
	BoundaryRowFields::Struct,
	ContainerProtocol,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerEndpointKind,
	"ContainerEndpoint",
	BoundaryRowFields::Struct,
	ContainerEndpoint,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerAdapterKind,
	"ContainerAdapter",
	BoundaryRowFields::Struct,
	ContainerAdapter,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerBridgeKind,
	"ContainerBridge",
	BoundaryRowFields::Struct,
	ContainerBridge,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerWireKind,
	"ContainerWire",
	BoundaryRowFields::Struct,
	ContainerWire,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerEnvelopeKind,
	"ContainerEnvelope",
	BoundaryRowFields::Struct,
	ContainerEnvelope,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerFrameKind,
	"ContainerFrame",
	BoundaryRowFields::Struct,
	ContainerFrame,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerPacketKind,
	"ContainerPacket",
	BoundaryRowFields::Struct,
	ContainerPacket,
	Validate_Boundary_Row
);
Define_Container_Row!(
	ContainerCodecKind,
	"ContainerCodec",
	BoundaryRowFields::Struct,
	ContainerCodec,
	Validate_Boundary_Row
);

// --- Runtime rows (Body = RuntimeRowFields::Struct) ---
Define_Container_Row!(
	ContainerProcessKind,
	"ContainerProcess",
	RuntimeRowFields::Struct,
	ContainerProcess,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerWorkerKind,
	"ContainerWorker",
	RuntimeRowFields::Struct,
	ContainerWorker,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerRuntimeKind,
	"ContainerRuntime",
	RuntimeRowFields::Struct,
	ContainerRuntime,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerHostKind,
	"ContainerHost",
	RuntimeRowFields::Struct,
	ContainerHost,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerSandboxKind,
	"ContainerSandbox",
	RuntimeRowFields::Struct,
	ContainerSandbox,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerEnvironmentKind,
	"ContainerEnvironment",
	RuntimeRowFields::Struct,
	ContainerEnvironment,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerSessionKind,
	"ContainerSession",
	RuntimeRowFields::Struct,
	ContainerSession,
	Validate_Runtime_Row
);
Define_Container_Row!(
	ContainerScopeKind,
	"ContainerScope",
	RuntimeRowFields::Struct,
	ContainerScope,
	Validate_Runtime_Row
);

// --- Collection rows (Body = CollectionRowFields::Struct) ---
Define_Container_Row!(
	ContainerSetKind,
	"ContainerSet",
	CollectionRowFields::Struct,
	ContainerSet,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerListKind,
	"ContainerList",
	CollectionRowFields::Struct,
	ContainerList,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerMapKind,
	"ContainerMap",
	CollectionRowFields::Struct,
	ContainerMap,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerTableKind,
	"ContainerTable",
	CollectionRowFields::Struct,
	ContainerTable,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerQueueKind,
	"ContainerQueue",
	CollectionRowFields::Struct,
	ContainerQueue,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerStoreKind,
	"ContainerStore",
	CollectionRowFields::Struct,
	ContainerStore,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerIndexKind,
	"ContainerIndex",
	CollectionRowFields::Struct,
	ContainerIndex,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerCacheKind,
	"ContainerCache",
	CollectionRowFields::Struct,
	ContainerCache,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerRegistryKind,
	"ContainerRegistry",
	CollectionRowFields::Struct,
	ContainerRegistry,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerPipelineKind,
	"ContainerPipeline",
	CollectionRowFields::Struct,
	ContainerPipeline,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerChannelKind,
	"ContainerChannel",
	CollectionRowFields::Struct,
	ContainerChannel,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerRouteKind,
	"ContainerRoute",
	CollectionRowFields::Struct,
	ContainerRoute,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerDeliveryKind,
	"ContainerDelivery",
	CollectionRowFields::Struct,
	ContainerDelivery,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerFacetKind,
	"ContainerFacet",
	CollectionRowFields::Struct,
	ContainerFacet,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerLinkKind,
	"ContainerLink",
	CollectionRowFields::Struct,
	ContainerLink,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerSlotKind,
	"ContainerSlot",
	CollectionRowFields::Struct,
	ContainerSlot,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerCellKind,
	"ContainerCell",
	CollectionRowFields::Struct,
	ContainerCell,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerEntryKind,
	"ContainerEntry",
	CollectionRowFields::Struct,
	ContainerEntry,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerMemberKind,
	"ContainerMember",
	CollectionRowFields::Struct,
	ContainerMember,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerChildKind,
	"ContainerChild",
	CollectionRowFields::Struct,
	ContainerChild,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerParentKind,
	"ContainerParent",
	CollectionRowFields::Struct,
	ContainerParent,
	Validate_Collection_Row
);
Define_Container_Row!(
	ContainerRootKind,
	"ContainerRoot",
	CollectionRowFields::Struct,
	ContainerRoot,
	Validate_Collection_Row
);

// --- Atom row kind (Body = Atom) and kind aliases ---
Define_Container_Row!(AtomKind, "Atom", crate::Atom, AtomContainer);
/// Kind alias: `NestKind` is `ContainerKind`.
pub type NestKind = crate::ContainerKind;
/// Kind alias: `UniverseKind` is `UniverseSubject`.
pub type UniverseKind = crate::UniverseSubject;
/// Row alias: `PlaceholderRow` is `Placeholder`.
pub type PlaceholderRow = crate::Placeholder;
