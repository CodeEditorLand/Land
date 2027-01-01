//! # Carrier::AlembicModel: alembic flows, the Alembic Register and the travel/genetic-distance benchmark
//!
//! ## Contract
//!
//! - An alembic flow is a semantics-preserving transformation from one
//!   realization/context to a more general, reusable canonical realization.
//!   `AlembicFlow = Container<AlembicFlowSubject>` is the ONE typed row for a
//!   touched file/type/flow re-organization: `AlembicFlowFields::Struct`
//!   carries typed slots only (`FlowID`, `Name`, closed
//!   `AlembicTransformation`, `Touched`, `Source`, `Target`,
//!   `CanonicalRestatement`, `Generalized`, typed `ReuseLinks`
//!   (`TypeRelationRow` rows over `Link<R>` markers), `Witness`, `Preserved`,
//!   `Travel`, `GeneticDistance`, `Consolidations`, `Deletions`, `Owner`,
//!   `FollowUps`, `State`).
//! - `AlembicTransformation::Enum` is the closed alembic operation family
//!   (ReModel, Translate, Generalize, Consolidate, Deduplicate, Condense,
//!   Reuse, Generate, DeleteSuperseded, Project, Normalize, Split, Merge,
//!   Rename); lifecycle reuses `NoticeStatus::Enum` (no parallel status enum).
//! - Benchmark: `Travel = reused realizations / possible contexts` and
//!   `GeneticDistance = divergent/duplicated concepts / total concepts` are
//!   canonical `ContainerRatio` values on every flow; `AlembicBenchmark`
//!   aggregates them (plus Reuse = flows with reuse links / flows) into a
//!   `ContainerMeasure` (1 flow = 1 C, coverage/fulfillment/ support
//!   score/weight/disabled) and `AlembicBenchmarkReport =
//!   Container<AlembicBenchmarkReportKind>` is the typed report row. Maximize
//!   travel/reuse, minimize genetic distance.
//! - `AlembicRegister = Container<AlembicRegisterKind>` is the ONE typed view
//!   over flows keyed by `FlowID` in an ordered `BBTreeMap` (no parallel table,
//!   cache or registry): `Register`, `Get`, `By_Transformation`, `By_Owner`,
//!   `By_State`, `Travel`, `Genetic_Distance`, `Reuse`, `Measure`, `Benchmark`,
//!   `To_Benchmark_Report`, `To_TypeRegistry`, `Equivalences`, `Parities`,
//!   `Law_Rows` and `Evaluate_Laws`.
//! - Projections reuse the canonical Ontology/SelfSolution owners:
//!   `To_TypeDescriptor` (closed Transformation family/category/meta-type with
//!   typed fields and canonical Schema/Entity relations; `Reuse_Rows` exposes
//!   the typed reuse links), `To_Equivalence` (EquivalentTo with witness),
//!   `To_Parity` (derived obligation with certificate when holding) and
//!   `Law_Rows` over the closed `LawKind` family (A1-A8 Alembic laws).
//! - `Seed_Rows`/`Seed_Flows()`/`Seed_Register()` are the procedural feed of
//!   the shared Alembic Register entries reported by every owner; the register
//!   is the work ledger and each row names its canonical restatement,
//!   generalized reusable type/framework, reuse links, travel and
//!   genetic-distance ratios, consolidations/deletions, owner, follow-ups and
//!   status.
//!
//! ## Limits
//!
//! - Declaration, register view, projection and benchmark only; persistence
//!   lives in Store::Derived, Maintain Validate/generation and human-readable
//!   docs are wired by the follow-up tasks.

// Closed alembic transformation family: how a touched file/type/flow is
// re-modeled.
crate::Define_Closed_Module!(
	AlembicTransformation,

	Default = ReModel,

	ReModel,

	Translate,

	Generalize,

	Consolidate,

	Deduplicate,

	Condense,

	Reuse,

	Generate,

	DeleteSuperseded,

	Project,

	Normalize,

	Split,

	Merge,

	Rename
);

impl AlembicTransformation::Enum {

	/// Whether this transformation generalizes the source into a reusable
	/// canonical type/framework.
	pub const fn Is_Generalizing(self) -> bool {
		matches!(
			self,

			Self::Generalize
				| Self::Consolidate
				| Self::Deduplicate
				| Self::Condense
				| Self::Reuse
				| Self::Generate
				| Self::Normalize
				| Self::Merge
		)
	}

	/// Whether this transformation removes or folds a superseded copy/shim.
	pub const fn Is_Removal(self) -> bool {
		matches!(
			self,

			Self::DeleteSuperseded
				| Self::Deduplicate
				| Self::Condense
				| Self::Merge
				| Self::Consolidate
		)
	}
}

/// Typed body row of one `AlembicFlow` Container.
pub mod AlembicFlowFields {
	/// One alembic flow row: touched artifacts, canonical restatement,
	/// generalized reusable type/framework, typed reuse links, preservation
	/// witness, travel/genetic-distance ratios, consolidations/deletions,
	/// owner, follow-ups and canonical lifecycle state.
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
		/// Stable alembic flow identity.
		pub FlowID: String,
		/// Canonical alembic flow name.
		pub Name: String,
		/// Closed alembic transformation applied.
		pub Transformation: super::AlembicTransformation::Enum,
		/// Touched file/type/flow identities restated by this flow.
		pub Touched: Vec<String>,
		/// Source realization/context identity.
		pub Source: String,
		/// Target canonical realization/context identity.
		pub Target: String,
		/// Canonical Container/Carrier/Ontology restatement of the source.
		pub CanonicalRestatement: String,
		/// Generalized reusable type/framework produced by this flow.
		pub Generalized: String,
		/// Typed reuse/realization links (`TypeRelationRow` rows over
		/// `Link<R>` markers).
		pub ReuseLinks:
			Vec<crate::Ontology::Relations::TypeRelationRow::Struct>,
		/// Semantics-preservation witness (empty when not preserved).
		pub Witness: String,
		/// Whether semantics are preserved across the travel.
		pub Preserved: bool,
		/// Travel ratio: reused realizations / possible contexts.
		pub Travel: crate::ContainerRatio,
		/// Genetic-distance ratio: divergent/duplicated concepts / total
		/// concepts.
		pub GeneticDistance: crate::ContainerRatio,
		/// Superseded copies consolidated into the canonical owner.
		pub Consolidations: Vec<String>,
		/// Superseded copies deleted in the same change.
		pub Deletions: Vec<String>,
		/// Owning agent/owner identity.
		pub Owner: String,
		/// Shared follow-up task identities (never hidden remaining work).
		pub FollowUps: Vec<String>,
		/// Canonical lifecycle state (reuses `NoticeStatus::Enum`; no parallel
		/// status enum).
		pub State: crate::NoticeStatus::Enum,
	}
}

/// Validates one alembic flow body: required slots, preservation witness, ratio
/// laws, typed links and follow-ups.
pub fn Validate_Alembic_Flow(
	Body: &AlembicFlowFields::Struct,
) -> Result<(), String> {
	if Body.FlowID.trim().is_empty() {
		return Err(String::from("alembic-flow: FlowID must not be empty"));
	}
	if Body.Name.trim().is_empty() {
		return Err(String::from("alembic-flow: Name must not be empty"));
	}
	if Body.Owner.trim().is_empty() {
		return Err(String::from("alembic-flow: Owner must not be empty"));
	}
	if Body.Source.trim().is_empty() || Body.Target.trim().is_empty() {
		return Err(format!(
			"alembic-flow: {} needs Source and Target identities",
			Body.FlowID
		));
	}
	if Body.CanonicalRestatement.trim().is_empty() {
		return Err(format!(
			"alembic-flow: {} needs a canonical restatement",
			Body.FlowID
		));
	}
	if Body.Generalized.trim().is_empty() {
		return Err(format!(
			"alembic-flow: {} needs a generalized reusable type/framework",
			Body.FlowID
		));
	}
	if Body.Touched.is_empty() {
		return Err(format!(
			"alembic-flow: {} touches no file/type/flow",
			Body.FlowID
		));
	}
	if Body.Preserved && Body.Witness.trim().is_empty() {
		return Err(format!(
			"alembic-flow: {} cannot preserve semantics without a witness",
			Body.FlowID
		));
	}
	Body.Travel.Validate()?;
	Body.GeneticDistance.Validate()?;
	if Body.Travel.Numerator.0 > Body.Travel.Denominator.0 {
		return Err(format!(
			"alembic-flow: {} travel numerator exceeds denominator",
			Body.FlowID
		));
	}
	if Body.GeneticDistance.Numerator.0 > Body.GeneticDistance.Denominator.0 {
		return Err(format!(
			"alembic-flow: {} genetic-distance numerator exceeds denominator",
			Body.FlowID
		));
	}
	for Relation in &Body.ReuseLinks {
		Relation.Validate()?;
	}
	if Body.Consolidations.iter().any(|Each| Each.trim().is_empty()) {
		return Err(format!(
			"alembic-flow: {} has an empty consolidation entry",
			Body.FlowID
		));
	}
	if Body.Deletions.iter().any(|Each| Each.trim().is_empty()) {
		return Err(format!(
			"alembic-flow: {} has an empty deletion entry",
			Body.FlowID
		));
	}
	if Body.FollowUps.iter().any(|Each| Each.trim().is_empty()) {
		return Err(format!(
			"alembic-flow: {} has an empty follow-up entry",
			Body.FlowID
		));
	}
	if matches!(
		Body.State,
		crate::NoticeStatus::Enum::Missing | crate::NoticeStatus::Enum::Stub
	) && Body.FollowUps.is_empty()
	{
		return Err(format!(
			"alembic-flow: {} is unresolved and names no shared follow-up",
			Body.FlowID
		));
	}
	Ok(())
}

crate::Define_Container_Kind!(
	AlembicFlowSubject,
	"AlembicFlow",
	AlembicFlowFields::Struct,
	Validate_Alembic_Flow
);
/// Canonical alembic flow row: `AlembicFlow = Container<AlembicFlowSubject>`.
pub type AlembicFlow = crate::Container<AlembicFlowSubject>;

impl AlembicFlow {
	/// Builds one alembic flow with default ratios and preserved state.
	pub fn New(
		FlowID: &str,
		Name: &str,
		Transformation: AlembicTransformation::Enum,
		Source: &str,
		Target: &str,
		Owner: &str,
	) -> Self {
		Self::From_Body(
			FlowID.to_string(),
			AlembicFlowFields::Struct {
				FlowID: FlowID.to_string(),
				Name: Name.to_string(),
				Transformation,
				Source: Source.to_string(),
				Target: Target.to_string(),
				Owner: Owner.to_string(),
				State: crate::NoticeStatus::Enum::Declared,
				..AlembicFlowFields::Struct::default()
			},
		)
	}
	/// Adds one touched file/type/flow identity.
	pub fn With_Touched(mut self, Touched: &str) -> Self {
		self.Body.Touched.push(Touched.to_string());
		self
	}
	/// Sets the canonical restatement.
	pub fn With_Restatement(mut self, Restatement: &str) -> Self {
		self.Body.CanonicalRestatement = Restatement.to_string();
		self
	}
	/// Sets the generalized reusable type/framework.
	pub fn With_Generalized(mut self, Generalized: &str) -> Self {
		self.Body.Generalized = Generalized.to_string();
		self
	}
	/// Adds one typed reuse link row.
	pub fn With_Reuse_Link(
		mut self,
		Relation: crate::Ontology::Relations::TypeRelationRow::Struct,
	) -> Self {
		self.Body.ReuseLinks.push(Relation);
		self
	}
	/// Sets the preservation witness and preserved flag.
	pub fn With_Witness(mut self, Preserved: bool, Witness: &str) -> Self {
		self.Body.Preserved = Preserved;
		self.Body.Witness = Witness.to_string();
		self
	}
	/// Sets the travel ratio.
	pub fn With_Travel(mut self, Numerator: u64, Denominator: u64) -> Self {
		self.Body.Travel = crate::ContainerRatio::New(
			crate::ContainerCount::New(Numerator),
			crate::ContainerCount::New(Denominator),
		);
		self
	}
	/// Sets the genetic-distance ratio.
	pub fn With_Genetic_Distance(
		mut self,
		Numerator: u64,
		Denominator: u64,
	) -> Self {
		self.Body.GeneticDistance = crate::ContainerRatio::New(
			crate::ContainerCount::New(Numerator),
			crate::ContainerCount::New(Denominator),
		);
		self
	}
	/// Adds one consolidation entry.
	pub fn With_Consolidation(mut self, Consolidation: &str) -> Self {
		self.Body.Consolidations.push(Consolidation.to_string());
		self
	}
	/// Adds one deletion entry.
	pub fn With_Deletion(mut self, Deletion: &str) -> Self {
		self.Body.Deletions.push(Deletion.to_string());
		self
	}
	/// Adds one shared follow-up task identity.
	pub fn With_FollowUp(mut self, FollowUp: &str) -> Self {
		self.Body.FollowUps.push(FollowUp.to_string());
		self
	}
	/// Sets the canonical lifecycle state.
	pub fn With_State(mut self, State: crate::NoticeStatus::Enum) -> Self {
		self.Body.State = State;
		self
	}
	/// Whether the flow is preserved and implemented/reachable/verified.
	pub fn Is_Complete(&self) -> bool {
		self.Body.Preserved
			&& matches!(
				self.Body.State,
				crate::NoticeStatus::Enum::Implemented
					| crate::NoticeStatus::Enum::Reachable
					| crate::NoticeStatus::Enum::Verified
			)
	}
	/// Counts this flow as one Container unit (1 C).
	pub fn Container_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(1)
	}
	/// Projects this flow to the canonical Ontology `TypeDescriptor` row
	/// (Transformation family).
	pub fn To_TypeDescriptor(&self) -> crate::Ontology::TypeDescriptor {
		let TypeID = format!("AlembicFlow:{}", self.Body.FlowID);
		let mut Descriptor = crate::Ontology::TypeDescriptor::New(
			TypeID.clone(),
			self.Body.Name.clone(),
			crate::Ontology::TypeFamily::Enum::Transformation,
			crate::Ontology::TypeCategory::Enum::Transformation,
			crate::Ontology::MetaType::Enum::Transformation,
		)
		.With_Role(crate::Ontology::TypeRole::Enum::Manifestation)
		.With_Role(crate::Ontology::TypeRole::Enum::Subject)
		.With_Capability(crate::Ontology::Capability::Enum::Transform)
		.With_Capability(crate::Ontology::Capability::Enum::Reference)
		.With_Alias(format!("Alembic:{}", self.Body.FlowID))
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("Transformation"),
			Type: String::from("AlembicTransformation"),
			Role: crate::Ontology::TypeRole::Enum::Subject,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Metadata,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("Source"),
			Type: String::from("TypeID"),
			Role: crate::Ontology::TypeRole::Enum::Origin,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Metadata,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("Target"),
			Type: String::from("TypeID"),
			Role: crate::Ontology::TypeRole::Enum::Manifestation,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Metadata,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("Travel"),
			Type: String::from("ContainerRatio"),
			Role: crate::Ontology::TypeRole::Enum::Subject,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Observation,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("GeneticDistance"),
			Type: String::from("ContainerRatio"),
			Role: crate::Ontology::TypeRole::Enum::Subject,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Observation,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("Owner"),
			Type: String::from("Text"),
			Role: crate::Ontology::TypeRole::Enum::Actor,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Metadata,
		})
		.With_Field(crate::Ontology::TypeField {
			Name: String::from("State"),
			Type: String::from("NoticeStatus"),
			Role: crate::Ontology::TypeRole::Enum::Subject,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Lifecycle,
		});
		Descriptor.Body.Module =
			String::from("Substrate/Carrier/Source/AlembicModel.rs");
		Descriptor.Body.Source =
			String::from("Substrate/Carrier/Source/AlembicModel.rs");
		Descriptor = Descriptor
			.With_Relation(
				crate::Ontology::Relations::TypeRelationRow::Struct::New(
					TypeID.clone(),
					String::from("Schema"),
					crate::RelationKind::Enum::IsA,
					String::from("alembic-flow-schema"),
				),
			)
			.With_Relation(
				crate::Ontology::Relations::TypeRelationRow::Struct::New(
					TypeID.clone(),
					String::from("Entity"),
					crate::RelationKind::Enum::Contains,
					String::from("alembic-flow-rows"),
				),
			);
		Descriptor
	}
	/// Typed reuse/realization relation rows of this flow (`TypeRelationRow`
	/// rows over `Link<R>` markers).
	pub fn Reuse_Rows(
		&self,
	) -> Vec<crate::Ontology::Relations::TypeRelationRow::Struct> {
		self.Body.ReuseLinks.clone()
	}
	/// Projects this flow to a canonical equivalence row (EquivalentTo, witness
	/// when preserved).
	pub fn To_Equivalence(&self) -> crate::Ontology::Equivalence {
		let Left = format!("Source:{}", self.Body.Source);
		let Right = format!("Canonical:{}", self.Body.Target);
		let Holds = self.Body.Preserved && !self.Body.Witness.trim().is_empty();
		let Witness = if self.Body.Witness.trim().is_empty() {
			format!("{} is not preserved", self.Body.FlowID)
		} else {
			self.Body.Witness.clone()
		};
		crate::Ontology::Equivalence::New(
			&format!("AlembicFlow:{}:Equivalence", self.Body.FlowID),
			&Left,
			&Right,
			crate::RelationKind::Enum::EquivalentTo,
			Holds,
			&Witness,
			"AlembicRegister:Land",
		)
	}
	/// Projects this flow to a canonical parity row over one derived obligation
	/// (certified when holding).
	pub fn To_Parity(&self) -> crate::Ontology::Parity {
		let Left = format!("Source:{}", self.Body.Source);
		let Right = format!("Canonical:{}", self.Body.Target);
		let Holds = self.Body.Preserved && !self.Body.Witness.trim().is_empty();
		let Witness = if self.Body.Witness.trim().is_empty() {
			format!("{} is not preserved", self.Body.FlowID)
		} else {
			self.Body.Witness.clone()
		};
		let Obligation = crate::Ontology::ParityObligation::Struct {
			ObligationID: format!(
				"AlembicFlow:{}:Obligation",
				self.Body.FlowID
			),
			Canonical: self.Body.Target.clone(),
			Left: Left.clone(),
			Right: Right.clone(),
			Relation: crate::RelationKind::Enum::EquivalentTo,
			Required: true,
			Holds,
			Witness,
		};
		let mut Parity = crate::Ontology::Parity::New(
			&format!("AlembicFlow:{}:Parity", self.Body.FlowID),
			&Left,
			&Right,
			"AlembicRegister:Land",
			vec![Obligation],
		);
		if Parity.Body.Holds {
			Parity.Body.CertificateID =
				format!("Certificate:{}", self.Body.FlowID);
		}
		Parity
	}
	/// Evaluates the eight closed Alembic laws (A1-A8) as typed LawRow rows.
	pub fn Law_Rows(&self) -> Vec<crate::LawRow> {
		let Row = |Law: crate::LawKind::Enum, Holds: bool, Witness: &str| {
			if Holds {
				crate::Hold_Law(Law, Witness)
			} else {
				crate::Violate_Law(Law, Witness)
			}
		};
		let Travel_Valid = self.Body.Travel.Validate().is_ok()
			&& self.Body.Travel.Numerator.0 <= self.Body.Travel.Denominator.0;
		let Distance_Valid = self.Body.GeneticDistance.Validate().is_ok()
			&& self.Body.GeneticDistance.Numerator.0
				<= self.Body.GeneticDistance.Denominator.0;
		let Equivalence = self.To_Equivalence();
		vec![
			Row(
				crate::LawKind::Enum::AlembicSemanticPreservation,
				self.Body.Preserved && !self.Body.Witness.trim().is_empty(),
				if self.Body.Preserved && !self.Body.Witness.trim().is_empty() {
					self.Body.Witness.as_str()
				} else {
					"semantics are not preserved with a witness"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicCanonicalRestatement,
				!self.Body.CanonicalRestatement.trim().is_empty()
					&& !self.Body.Touched.is_empty(),
				if !self.Body.CanonicalRestatement.trim().is_empty()
					&& !self.Body.Touched.is_empty()
				{
					"every touched file/type/flow has a canonical restatement"
				} else {
					"missing canonical restatement or touched artifacts"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicReuseMaximality,
				!self.Body.ReuseLinks.is_empty()
					&& !self.Body.Generalized.trim().is_empty(),
				if !self.Body.ReuseLinks.is_empty()
					&& !self.Body.Generalized.trim().is_empty()
				{
					"generalized type/framework travels through reuse links"
				} else {
					"generalized type/framework has no reuse link"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicGeneticDistanceMinimality,
				self.Body.GeneticDistance.Numerator.0 == 0
					|| !self.Body.FollowUps.is_empty(),
				if self.Body.GeneticDistance.Numerator.0 == 0
					|| !self.Body.FollowUps.is_empty()
				{
					"remaining divergence is zero or named by shared follow-ups"
				} else {
					"remaining genetic distance is hidden"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicConsolidationMonotonicity,
				self.Body
					.Consolidations
					.iter()
					.all(|Each| !Each.trim().is_empty())
					&& self
						.Body
						.Deletions
						.iter()
						.all(|Each| !Each.trim().is_empty()),
				"consolidations and deletions are recorded on the flow",
			),
			Row(
				crate::LawKind::Enum::AlembicBenchmarkMeasurability,
				Travel_Valid && Distance_Valid,
				if Travel_Valid && Distance_Valid {
					"travel and genetic distance are valid ContainerRatio measures"
				} else {
					"travel or genetic-distance ratio violates the measurement law"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicFollowUpCompleteness,
				self.Is_Complete() || !self.Body.FollowUps.is_empty(),
				if self.Is_Complete() || !self.Body.FollowUps.is_empty() {
					"flow is complete or names shared follow-ups"
				} else {
					"unfinished flow hides remaining work"
				},
			),
			Row(
				crate::LawKind::Enum::AlembicEquivalenceCertificate,
				Equivalence.Validate().is_ok()
					&& (!Equivalence.Body.Holds
						|| !self.Body.Witness.trim().is_empty()),
				if Equivalence.Validate().is_ok() {
					"equivalence row is valid with witness"
				} else {
					"equivalence projection is invalid"
				},
			),
		]
	}
}

/// Typed body row of one `AlembicRegister` Container: flows keyed by `FlowID`.
pub mod AlembicRegisterRow {
	use bbtree::unsync::BBTreeMap;

	/// One alembic register view row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Stable register identity.
		pub RegisterID: String,

		/// Canonical register name.
		pub Name: String,

		/// Alembic flow rows keyed by FlowID (ordered BBTreeMap, one owner).
		pub Flows: BBTreeMap<String, super::AlembicFlow>,
	}
}

/// Validates one alembic register body: non-empty identity/name, keyed flows
/// and every flow valid.
pub fn Validate_Alembic_Register(
	Body: &AlembicRegisterRow::Struct,
) -> Result<(), String> {

	if Body.RegisterID.trim().is_empty() {
		return Err(String::from(
			"alembic-register: RegisterID must not be empty",
		));
	}

	if Body.Name.trim().is_empty() {
		return Err(String::from("alembic-register: Name must not be empty"));
	}

	for (Key, Flow) in Body.Flows.iter() {
		if Key != &Flow.Body.FlowID {
			return Err(format!(
				"alembic-register: flow {} is keyed by {}",

				Flow.Body.FlowID, Key
			));
		}

		Flow.Validate()?;
	}

	Ok(())
}

crate::Define_Container_Kind!(
	AlembicRegisterKind,

	"AlembicRegister",

	AlembicRegisterRow::Struct,

	Validate_Alembic_Register
);

/// Canonical alembic register view: `AlembicRegister =
/// Container<AlembicRegisterKind>`.
pub type AlembicRegister = crate::Container<AlembicRegisterKind>;

impl AlembicRegister {

	/// Builds an empty canonical alembic register view.
	pub fn New() -> Self {
		Self::From_Body(
			String::from("AlembicRegister:Land"),

			AlembicRegisterRow::Struct {
				RegisterID: String::from("AlembicRegister:Land"),
				Name: String::from("Alembic"),
				Flows: BBTreeMap::default(),
			},
		)
	}

	/// Builds a register from typed alembic flows keyed by each flow's FlowID.
	pub fn From_Flows(Flows: Vec<AlembicFlow>) -> Self {
		let mut Register = Self::New();

		for Flow in Flows {
			Register.Register(Flow);
		}

		Register
	}

	/// Inserts or replaces one alembic flow keyed by its FlowID.
	pub fn Register(&mut self, Flow: AlembicFlow) {
		let Key = Flow.Body.FlowID.clone();

		let _ = self.Body.Flows.insert(Key, Flow);
	}

	/// Builder form of `Register`.
	pub fn With(mut self, Flow: AlembicFlow) -> Self {
		self.Register(Flow);

		self
	}

	/// Looks up one alembic flow by FlowID.
	pub fn Get(&self, ID: &str) -> Option<&AlembicFlow> {
		self.Body.Flows.get(ID)
	}

	/// Whether one alembic flow exists for a FlowID.
	pub fn Contains(&self, ID: &str) -> bool {
		self.Body.Flows.get(ID).is_some()
	}

	/// Number of alembic flows.
	pub fn Len(&self) -> usize { self.Body.Flows.len() }

	/// Whether the register holds no alembic flows.
	pub fn Is_Empty(&self) -> bool { self.Body.Flows.is_empty() }

	/// Every alembic flow in ordered FlowID order.
	pub fn Flows(&self) -> Vec<&AlembicFlow> {
		self.Body.Flows.values().collect()
	}

	/// Every registered FlowID in ordered order.
	pub fn IDs(&self) -> Vec<String> {
		self.Body.Flows.values().map(|Each| Each.Body.FlowID.clone()).collect()
	}

	/// Flows applying one closed alembic transformation.
	pub fn By_Transformation(
		&self,

		Transformation: AlembicTransformation::Enum,
	) -> Vec<&AlembicFlow> {
		self.Body
			.Flows
			.values()
			.filter(|Each| Each.Body.Transformation == Transformation)
			.collect()
	}

	/// Flows owned by one owner.
	pub fn By_Owner(&self, Owner: &str) -> Vec<&AlembicFlow> {
		self.Body
			.Flows
			.values()
			.filter(|Each| Each.Body.Owner == Owner)
			.collect()
	}

	/// Flows in one canonical lifecycle state.
	pub fn By_State(
		&self,

		State: crate::NoticeStatus::Enum,
	) -> Vec<&AlembicFlow> {
		self.Body
			.Flows
			.values()
			.filter(|Each| Each.Body.State == State)
			.collect()
	}

	/// Aggregate travel ratio: reused realizations / possible contexts.
	pub fn Travel(&self) -> crate::ContainerRatio {
		let mut Numerator = 0u64;

		let mut Denominator = 0u64;

		for Flow in self.Body.Flows.values() {
			Numerator += Flow.Body.Travel.Numerator.0;

			Denominator += Flow.Body.Travel.Denominator.0;
		}

		crate::ContainerRatio::New(
			crate::ContainerCount::New(Numerator),

			crate::ContainerCount::New(Denominator),
		)
	}

	/// Aggregate genetic-distance ratio: divergent/duplicated concepts / total
	/// concepts.
	pub fn Genetic_Distance(&self) -> crate::ContainerRatio {
		let mut Numerator = 0u64;

		let mut Denominator = 0u64;

		for Flow in self.Body.Flows.values() {
			Numerator += Flow.Body.GeneticDistance.Numerator.0;

			Denominator += Flow.Body.GeneticDistance.Denominator.0;
		}

		crate::ContainerRatio::New(
			crate::ContainerCount::New(Numerator),

			crate::ContainerCount::New(Denominator),
		)
	}

	/// Reuse ratio: flows carrying at least one typed reuse link / all flows.
	pub fn Reuse(&self) -> crate::ContainerRatio {
		let Total = self.Body.Flows.len() as u64;

		let Reused = self
			.Body
			.Flows
			.values()
			.filter(|Each| !Each.Body.ReuseLinks.is_empty())
			.count() as u64;

		crate::ContainerRatio::New(
			crate::ContainerCount::New(Reused),

			crate::ContainerCount::New(Total),
		)
	}

	/// Total consolidations recorded across flows.
	pub fn Consolidations(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(
			self.Body
				.Flows
				.values()
				.map(|Each| Each.Body.Consolidations.len() as u64)
				.sum(),
		)
	}

	/// Total deletions recorded across flows.
	pub fn Deletions(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(
			self.Body
				.Flows
				.values()
				.map(|Each| Each.Body.Deletions.len() as u64)
				.sum(),
		)
	}

	/// Measures the register in Container units (1 flow = 1 C): count, weight,
	/// coverage, fulfillment, support score and disabled.
	pub fn Measure(&self) -> crate::ContainerMeasure {
		let Total = self.Body.Flows.len() as u64;

		let mut Covered = 0u64;

		let mut Fulfilled = 0u64;

		let mut Disabled = 0u64;

		let mut Weight = 0u64;

		for Flow in self.Body.Flows.values() {
			if Flow.Body.Travel.Validate().is_ok()

				&& Flow.Body.GeneticDistance.Validate().is_ok()

				&& !Flow.Body.CanonicalRestatement.trim().is_empty()

			{
				Covered += 1;
			}

			if Flow.Is_Complete() {
				Fulfilled += 1;
			}

			if matches!(Flow.Body.State, crate::NoticeStatus::Enum::Disabled) {
				Disabled += 1;
			}

			Weight += Flow.Body.ReuseLinks.len() as u64;
		}

		let Travel = self.Travel();

		let Distance = self.Genetic_Distance();

		let Score = (Travel.Ratio() * (1.0 - Distance.Ratio()) * 100.0)
			.clamp(0.0, 100.0);

		crate::ContainerMeasure {
			Unit: crate::ContainerUnit,

			Count: crate::ContainerCount::New(Total),

			Weight: crate::ContainerWeight::New(Weight),

			Coverage: crate::ContainerRatio::Coverage(
				crate::ContainerCount::New(Covered),

				crate::ContainerCount::New(Total),
			),

			Fulfillment: crate::ContainerRatio::Fulfillment(
				crate::ContainerCount::New(Fulfilled),

				crate::ContainerCount::New(Total),
			),

			Support_Score: crate::ContainerScore::New(
				Score,

				crate::ContainerWeight::New(Weight),
			),

			Disabled: crate::ContainerCount::New(Disabled),
		}
	}

	/// Computes the travel/genetic-distance benchmark over every flow.
	pub fn Benchmark(&self) -> AlembicBenchmark {
		AlembicBenchmark {
			Flows: crate::ContainerCount::New(self.Body.Flows.len() as u64),

			Travel: self.Travel(),

			GeneticDistance: self.Genetic_Distance(),

			Reuse: self.Reuse(),

			Consolidations: self.Consolidations(),

			Deletions: self.Deletions(),

			Measure: self.Measure(),

			Complete: self.Body.Flows.values().all(|Each| Each.Is_Complete()),
		}
	}

	/// Projects the benchmark to a typed report Container row.
	pub fn To_Benchmark_Report(&self) -> AlembicBenchmarkReport {
		AlembicBenchmarkReport::New("AlembicRegister", self.Benchmark())
	}

	/// Projects every flow to a canonical Ontology TypeRegistry (one
	/// classification).
	pub fn To_TypeRegistry(&self) -> crate::Ontology::TypeRegistry {
		let mut Descriptors = crate::Ontology::Builtin_Descriptors();

		Descriptors.extend(
			self.Body.Flows.values().map(|Each| Each.To_TypeDescriptor()),
		);

		crate::Ontology::TypeRegistry::From_Descriptors(Descriptors)
	}

	/// Projects every flow to a canonical equivalence row.
	pub fn Equivalences(&self) -> Vec<crate::Ontology::Equivalence> {
		self.Body.Flows.values().map(|Each| Each.To_Equivalence()).collect()
	}

	/// Projects every flow to a canonical parity row.
	pub fn Parities(&self) -> Vec<crate::Ontology::Parity> {
		self.Body.Flows.values().map(|Each| Each.To_Parity()).collect()
	}

	/// Every Alembic law row (A1-A8) across every flow.
	pub fn Law_Rows(&self) -> Vec<crate::LawRow> {
		let mut Rows: Vec<crate::LawRow> = Vec::new();

		for Flow in self.Body.Flows.values() {
			Rows.extend(Flow.Law_Rows());
		}

		Rows
	}

	/// Reports every violated Alembic law row.
	pub fn Evaluate_Laws(&self) -> Vec<crate::LawViolation> {
		crate::Evaluate_Law_Rows(&self.Law_Rows())
	}
}

/// Typed travel/genetic-distance benchmark value in Container measurement
/// units.
#[derive(
	Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct AlembicBenchmark {
	/// Number of alembic flows measured.
	pub Flows: crate::ContainerCount,
	/// Aggregate travel ratio: reused realizations / possible contexts.
	pub Travel: crate::ContainerRatio,
	/// Aggregate genetic-distance ratio: divergent/duplicated concepts / total
	/// concepts.
	pub GeneticDistance: crate::ContainerRatio,
	/// Reuse ratio: flows with reuse links / all flows.
	pub Reuse: crate::ContainerRatio,
	/// Consolidations recorded across flows.
	pub Consolidations: crate::ContainerCount,
	/// Deletions recorded across flows.
	pub Deletions: crate::ContainerCount,
	/// Canonical ContainerMeasure over the flows (1 flow = 1 C).
	pub Measure: crate::ContainerMeasure,
	/// Whether every measured flow is preserved and implemented.
	pub Complete: bool,
}
impl Eq for AlembicBenchmark {}
impl AlembicBenchmark {
	/// Validates ratios, ratio laws and the embedded ContainerMeasure.
	pub fn Validate(&self) -> Result<(), String> {
		self.Travel.Validate()?;
		self.GeneticDistance.Validate()?;
		self.Reuse.Validate()?;
		if self.Travel.Numerator.0 > self.Travel.Denominator.0 {
			return Err(String::from(
				"alembic-benchmark: travel numerator exceeds denominator",
			));
		}
		if self.GeneticDistance.Numerator.0 > self.GeneticDistance.Denominator.0
		{
			return Err(String::from(
				"alembic-benchmark: genetic-distance numerator exceeds denominator",
			));
		}
		if self.Reuse.Numerator.0 > self.Reuse.Denominator.0 {
			return Err(String::from(
				"alembic-benchmark: reuse numerator exceeds denominator",
			));
		}
		self.Measure.Validate()?;
		if self.Measure.Count != self.Flows {
			return Err(format!(
				"alembic-benchmark: measure count {} does not match flows {}",
				self.Measure.Count.0, self.Flows.0
			));
		}
		Ok(())
	}
	/// Alembicness score (0..=100): travel weighted by preserved generality (1
	/// - genetic distance).
	pub fn Alembic_Score(&self) -> crate::ContainerScore {
		let Score = (100.0
			* self.Travel.Ratio()
			* (1.0 - self.GeneticDistance.Ratio()))
		.clamp(0.0, 100.0);
		crate::ContainerScore::New(Score, self.Measure.Weight)
	}
	/// Projects the travel ratio to the canonical ContainerCoverage measurement
	/// row.
	pub fn Travel_Coverage(&self) -> Result<crate::ContainerCoverage, String> {
		crate::New_Coverage(
			"Alembic:Travel:Coverage",
			self.Travel.Numerator,
			self.Travel.Denominator,
		)
		.map_err(|Why| Why.to_string())
	}
	/// Whether travel is high and genetic distance is low in ContainerRatio
	/// terms.
	pub fn Is_Aligned(&self) -> bool {
		self.Travel.Ratio() >= 0.5
			&& self.GeneticDistance.Ratio() <= 0.5
			&& self.Validate().is_ok()
	}
}

/// Typed body row of one `AlembicBenchmarkReport` Container.
pub mod AlembicBenchmarkReportRow {
	/// One benchmark report row.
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
		/// Stable report identity.
		pub ReportID: String,
		/// Owning register/agent identity.
		pub Owner: String,
		/// Typed benchmark value.
		pub Benchmark: super::AlembicBenchmark,
		/// Evidence anchor (static register; verification deferred).
		pub Evidence: String,
		/// Canonical lifecycle state.
		pub State: crate::NoticeStatus::Enum,
	}
}
/// Validates one benchmark report body.
pub fn Validate_Alembic_Benchmark_Report(
	Body: &AlembicBenchmarkReportRow::Struct,
) -> Result<(), String> {
	if Body.ReportID.trim().is_empty() {
		return Err(String::from(
			"alembic-benchmark-report: ReportID must not be empty",
		));
	}
	if Body.Owner.trim().is_empty() {
		return Err(String::from(
			"alembic-benchmark-report: Owner must not be empty",
		));
	}
	Body.Benchmark.Validate()?;
	Ok(())
}
crate::Define_Container_Kind!(
	AlembicBenchmarkReportKind,
	"AlembicBenchmarkReport",
	AlembicBenchmarkReportRow::Struct,
	Validate_Alembic_Benchmark_Report
);
/// Canonical benchmark report row: `AlembicBenchmarkReport =
/// Container<AlembicBenchmarkReportKind>`.
pub type AlembicBenchmarkReport = crate::Container<AlembicBenchmarkReportKind>;
impl AlembicBenchmarkReport {
	/// Builds one benchmark report row owned by the named owner.
	pub fn New(Owner: &str, Benchmark: AlembicBenchmark) -> Self {
		Self::From_Body(
			String::from("AlembicBenchmarkReport:Land"),
			AlembicBenchmarkReportRow::Struct {
				ReportID: String::from("AlembicBenchmarkReport:Land"),
				Owner: Owner.to_string(),
				Benchmark,
				Evidence: String::from(
					"static alembic register benchmark (verification deferred)",
				),
				State: crate::NoticeStatus::Enum::Implemented,
			},
		)
	}
}

/// One static authored alembic register row (the procedural feed for
/// `Seed_Flows`).
pub struct AlembicSeedRow {
	/// Stable alembic flow identity.
	pub FlowID: &'static str,
	/// Canonical alembic flow name.
	pub Name: &'static str,
	/// Closed alembic transformation applied.
	pub Transformation: AlembicTransformation::Enum,
	/// Touched file/type/flow identities restated by this flow.
	pub Touched: &'static [&'static str],
	/// Source realization/context identity.
	pub Source: &'static str,
	/// Target canonical realization/context identity.
	pub Target: &'static str,
	/// Canonical Container/Carrier/Ontology restatement of the source.
	pub CanonicalRestatement: &'static str,
	/// Generalized reusable type/framework produced by this flow.
	pub Generalized: &'static str,
	/// Typed reuse/realization links `(Source, Target, Relation, Label)`.
	pub ReuseLinks: &'static [(
		&'static str,
		&'static str,
		crate::RelationKind::Enum,
		&'static str,
	)],
	/// Semantics-preservation witness.
	pub Witness: &'static str,
	/// Travel ratio `(reused realizations, possible contexts)`.
	pub Travel: (u64, u64),
	/// Genetic-distance ratio `(divergent/duplicated concepts, total
	/// concepts)`.
	pub GeneticDistance: (u64, u64),
	/// Superseded copies consolidated into the canonical owner.
	pub Consolidations: &'static [&'static str],
	/// Superseded copies deleted in the same change.
	pub Deletions: &'static [&'static str],
	/// Owning agent/owner identity.
	pub Owner: &'static str,
	/// Shared follow-up task identities.
	pub FollowUps: &'static [&'static str],
	/// Canonical lifecycle state.
	pub State: crate::NoticeStatus::Enum,
}
impl AlembicSeedRow {
	/// Projects this static register row into one canonical `AlembicFlow`
	/// Container.
	pub fn To_Flow(&self) -> AlembicFlow {
		let ReuseLinks: Vec<
			crate::Ontology::Relations::TypeRelationRow::Struct,
		> = self
			.ReuseLinks
			.iter()
			.map(|(From, To, Relation, Label)| {
				crate::Ontology::Relations::TypeRelationRow::Struct::New(
					(*From).to_string(),
					(*To).to_string(),
					*Relation,
					(*Label).to_string(),
				)
			})
			.collect();
		AlembicFlow::From_Body(
			self.FlowID.to_string(),
			AlembicFlowFields::Struct {
				FlowID: self.FlowID.to_string(),
				Name: self.Name.to_string(),
				Transformation: self.Transformation,
				Touched: self
					.Touched
					.iter()
					.map(|Each| (*Each).to_string())
					.collect(),
				Source: self.Source.to_string(),
				Target: self.Target.to_string(),
				CanonicalRestatement: self.CanonicalRestatement.to_string(),
				Generalized: self.Generalized.to_string(),
				ReuseLinks,
				Witness: self.Witness.to_string(),
				Preserved: true,
				Travel: crate::ContainerRatio::New(
					crate::ContainerCount::New(self.Travel.0),
					crate::ContainerCount::New(self.Travel.1),
				),
				GeneticDistance: crate::ContainerRatio::New(
					crate::ContainerCount::New(self.GeneticDistance.0),
					crate::ContainerCount::New(self.GeneticDistance.1),
				),
				Consolidations: self
					.Consolidations
					.iter()
					.map(|Each| (*Each).to_string())
					.collect(),
				Deletions: self
					.Deletions
					.iter()
					.map(|Each| (*Each).to_string())
					.collect(),
				Owner: self.Owner.to_string(),
				FollowUps: self
					.FollowUps
					.iter()
					.map(|Each| (*Each).to_string())
					.collect(),
				State: self.State,
			},
		)
	}
}
/// Builds the procedural Alembic Register seed flows from `Seed_Rows`.
pub fn Seed_Flows() -> Vec<AlembicFlow> {
	Seed_Rows.iter().map(|Each| Each.To_Flow()).collect()
}
/// Builds the procedural Alembic Register view from `Seed_Rows`.
pub fn Seed_Register() -> AlembicRegister {
	AlembicRegister::From_Flows(Seed_Flows())
}
/// The static authored Alembic Register rows (touched file/type/flow, canonical
/// restatement, generalized reusable type/framework, reuse links,
/// travel/genetic-distance ratios, consolidations, deletions, owner,
/// follow-ups, status).
pub const Seed_Rows: &[AlembicSeedRow] = &[
	AlembicSeedRow {
		FlowID: "Alembic:CoreSchema:ContainerCarrierCore",
		Name: "Core Container/Carrier schema and closed families",
		Transformation: AlembicTransformation::Enum::Generalize,
		Touched: &[
			"Substrate/Carrier/Source/ContainerSchema.rs",
			"Substrate/Carrier/Source/RelationModel.rs",
			"Substrate/Carrier/Source/CarrierModel.rs",
			"Substrate/Carrier/Source/PlaceholderModel.rs",
			"Substrate/Carrier/Source/MeasureModel.rs",
			"Substrate/Carrier/Source/SchemaModel.rs",
			"Substrate/Carrier/Source/ContractModel.rs",
			"Substrate/Carrier/Source/ClosedFamilyModel.rs",
			"Substrate/Carrier/Source/MeasureRowModel.rs",
			"Substrate/Carrier/Source/LawModel.rs",
			"Substrate/Carrier/Source/TermModel.rs",
			"Substrate/Carrier/Source/ConnectorModel.rs",
			"Substrate/Carrier/Source/FunctionalityModel.rs",
			"Substrate/Carrier/Source/RowHelperModel.rs",
			"Element/Common/Configuration/Source/Notice/Notice.rs",
		],

		Source: "legacy parallel Notice/Surface/TypeShape/State/Measurement/Pattern/Validate rows",

		Target: "Carrier::Container<Subject: Kind> + Carrier::Kind + Carrier::Link<R>",

		CanonicalRestatement: "one Container<Subject: Kind> row/constructor, Notice/Row/Item aliases, typed Kind slots, Link<R>, Facet/Facets, Channel, Placeholder, ContainerMeasure",

		Generalized: "ContainerSchema + ClosedFamilyModel + RelationModel + MeasureModel + FunctionalityModel",

		ReuseLinks: &[
			(
				"Carrier::ContainerSchema::Container",

				"Carrier::CarrierModel::Carrier",

				crate::RelationKind::Enum::Implements,

				"one row constructor",
			),

			(
				"Carrier::ClosedFamilyModel::Define_Closed_Module",

				"Carrier::RelationModel::RelationKind",

				crate::RelationKind::Enum::Generates,

				"closed family",
			),

			(
				"Carrier::MeasureModel::ContainerMeasure",

				"Carrier::SchemaModel::MeasurementRowFields",

				crate::RelationKind::Enum::Provides,

				"measure slot",
			),
		],

		Witness: "L1-L14 typed schema and measurement laws hold over one row constructor",

		Travel: (100, 100),

		GeneticDistance: (0, 19),

		Consolidations: &[
			"Surface-shaped Notice subjects 19 -> 7",

			"9 closed Carrier families on one macro",

			"80+ row kinds on one Define_Container_Row! macro",
		],

		Deletions: &[
			"MeasureFields",

			"NoticeCompat/NoticeEdge/NoticeNode/NoticeGap",

			"Surface::Graph/Schema/Closure/SurfaceTaxonomy",

			"TypeShape/State/Measurement/Pattern/Validate duplicates",
		],

		Owner: "core-schema-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:TypeScript:ContainerCarrierMirror",

		Name: "TypeScript Container/Carrier/Ontology owner and primitives",

		Transformation: AlembicTransformation::Enum::Translate,

		Touched: &[
			"Element/Common/TypeScript/Interface/Container.ts",

			"Element/Common/TypeScript/Interface/Container/**",

			"Element/Common/TypeScript/Function/Container.ts",

			"Element/Common/TypeScript/Interface/Ontology.ts",

			"Element/Common/TypeScript/Function/Ontology.ts",

			"Element/Common/TypeScript/Function/**",
		],

		Source: "TS per-domain row/DTO/primitive types",

		Target: "Element/Common/TypeScript/Interface/Container.ts + Interface/Ontology.ts",

		CanonicalRestatement: "one generic TS Container<Subject extends Kind> with typed Body + 16 slots; Entity/Carrier<S>/Link<R>/Facet/Facets/Channel/Placeholder/Atom/ContainerRef/Universe/Graph/ContainerMeasure derive from it",

		Generalized: "CreateContainer/CreateNotice/CreateLink/CreateFacet/CreatePlaceholder/CreateChannel/CreateContainerRegistry/CreateContainerGraph/ValidateContainer/MeasureContainer + TS Ontology mirror",

		ReuseLinks: &[
			(
				"TS:Interface/Container.ts",

				"Rust:Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::EquivalentTo,

				"cross-language equivalence",
			),

			(
				"TS:Interface/Ontology.ts",

				"Rust:Carrier::Ontology",

				crate::RelationKind::Enum::MapsTo,

				"ontology mirror",
			),
		],

		Witness: "same NoticeID/Body/slot names and ontology names across Rust and TS",

		Travel: (100, 100),

		GeneticDistance: (0, 1),

		Consolidations: &[
			"DI Container renamed ServiceContainer",

			"MeasureFields deleted",
		],

		Deletions: &["parallel TS row roots", "TS MeasureFields"],

		Owner: "typescript-conversion-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Framework:RowHelperLawTermConnector",

		Name: "RowHelper, Law, Term, MeasureRow, Connector/Projection and Rename owners",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Substrate/Carrier/Source/RowHelperModel.rs",

			"Substrate/Carrier/Source/LawModel.rs",

			"Substrate/Carrier/Source/TermModel.rs",

			"Substrate/Carrier/Source/MeasureRowModel.rs",

			"Substrate/Carrier/Source/ConnectorModel.rs",

			"Substrate/Carrier/Source/ClosedFamilyModel.rs",

			"Substrate/Carrier/Source/RelationModel.rs",

			"Substrate/Carrier/Source/PlaceholderModel.rs",

			"Substrate/Carrier/Source/Library.rs",

			"Substrate/Carrier/Source/Ontology/Migration/Rename.rs",
		],

		Source: "per-crate *_From boilerplate, duplicate BoundaryModel, duplicate Ontology lines, synthetic Template identity",

		Target: "Substrate/Carrier/Source/RowHelperModel.rs + LawModel.rs + TermModel.rs + MeasureRowModel.rs + ConnectorModel.rs + Ontology/Migration/Rename.rs",

		CanonicalRestatement: "ContainerRow blanket trait, LawKind/LawRow, Term->Carrier interpretation, measurement row constructors, Connector/Projection descriptors, Define_Closed_Module! families, PropagationMap/RenameBatch/RenameCertificate",

		Generalized: "ContainerRow + LawRow + Term/Algebra/Morphism + Connector/Projection + RenameCertificate",

		ReuseLinks: &[
			(
				"Carrier::RowHelperModel::ContainerRow",

				"Carrier::ContainerSchema::Kind",

				crate::RelationKind::Enum::Implements,

				"blanket row helper",
			),

			(
				"Carrier::LawModel::LawRow",

				"Carrier::Ontology::Certificate",

				crate::RelationKind::Enum::Provides,

				"law evidence",
			),

			(
				"Carrier::Ontology::Rename::PropagationMap",

				"Carrier::Ontology::MigrationRegistry",

				crate::RelationKind::Enum::DependsOn,

				"one manifest",
			),
		],

		Witness: "14 Substrate crates adopt ContainerRow; every Carrier closed family is declared on one macro",

		Travel: (14, 14),

		GeneticDistance: (0, 25),

		Consolidations: &[
			"~25 closed families deduplicated",

			"duplicate BoundaryModel deleted",

			"duplicate Ontology declarations removed",
		],

		Deletions: &[
			"BoundaryModel",

			"per-family ALL/As_Str/From_Str boilerplate",

			"synthetic Template/Value/<Name> identity",

			"dead ModuleSchema _Instances allocation",
		],

		Owner: "framework-invention-owner",

		FollowUps: &["task-87", "task-195", "task-213", "task-222"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Tests:TransportManifestRows",

		Name: "TransportManifest row fixtures and behavior tests",

		Transformation: AlembicTransformation::Enum::Reuse,

		Touched: &[
			"Element/Common/Test/TransportManifest/Support/BaseEntry.rs",

			"Element/Common/Test/TransportManifest/Support/ChannelEntry.rs",

			"Element/Common/Test/TransportManifest/Support/EventEntry.rs",

			"Element/Common/Test/TransportManifest/Support/BaseChannel.rs",

			"Element/Common/Test/TransportManifest/Validate/Container_Rows_Enforce_Identity_And_Channel_Projections.rs",

			"Element/Maintain/Test/Validate.rs",
		],

		Source: "hand-built EntryRow/ChannelRow fixtures and duplicated identity-sync",

		Target: "canonical Build_Entry_Row/Build_Channel_Row + EntryBody/ChannelBody",

		CanonicalRestatement: "fixtures travel through canonical row constructors; assertions parameterized over Entry/Channel/Event variants and derived invariants",

		Generalized: "row-integrity, closed-table, projection, DAG, single-owner and derived-count behavior contracts",

		ReuseLinks: &[(
			"Common::Test::TransportManifest::Support::BaseEntry",

			"Common::Transport::Manifest::Build_Entry_Row",

			crate::RelationKind::Enum::DependsOn,

			"canonical row constructor",
		)],

		Witness: "row construction paths 3 -> 1; identity-sync logic 2 -> 0",

		Travel: (3, 3),

		GeneticDistance: (0, 3),

		Consolidations: &["Entry/Channel/Event fixtures unified"],

		Deletions: &["duplicated identity-sync logic"],

		Owner: "tests-behavior-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:AllCrates:CoverageAudit",

		Name: "Workspace crate/package coverage audit in Container units",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Cargo.toml",

			"package.json",

			"Element/*/Cargo.toml",

			"Substrate/*/Cargo.toml",
		],

		Source: "workspace topology discovery",

		Target: "Carrier::Ontology::Migration + ContainerCoverage/ContainerFulfillment/ContainerRatio",

		CanonicalRestatement: "1 crate/package = 1 Container; coverage/fulfillment/ratio measured in Container units; no parallel hand table",

		Generalized: "WorkspaceTopology -> Model::Crate/Package -> Container rows",

		ReuseLinks: &[
			(
				"WorkspaceTopology::Model::Crate",

				"Carrier::Ontology::MigrationRegistry",

				crate::RelationKind::Enum::MapsTo,

				"crate coverage rows",
			),

			(
				"Carrier::MeasureRowModel::ContainerCoverage",

				"Carrier::Ontology::MigrationRegistry",

				crate::RelationKind::Enum::Measures,

				"coverage",
			),
		],

		Witness: "177/177 crate Containers with owning task; 10/10 packages classified; 0 parallel owners",

		Travel: (177, 177),

		GeneticDistance: (0, 177),

		Consolidations: &[
			"generated projections 149 new-algebra hits / 0 legacy hits across 321 generated files",
		],

		Deletions: &["Element/Water retired archive (20 crates, 11,878 files)"],

		Owner: "all-crates-owner",

		FollowUps: &["task-137", "task-161", "task-196", "task-201"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:EmbeddedTests:BehaviorContracts",

		Name: "Embedded tests converted to typed behavior contracts",

		Transformation: AlembicTransformation::Enum::Condense,

		Touched: &["Element/Common/Test/**", "Element/Maintain/Test/**"],

		Source: "~50 embedded test/source files with literal/copied tables",

		Target: "canonical owner contracts (row-integrity, closed-table, projection, DAG, discovery, single-owner, derived-count)",

		CanonicalRestatement: "tests assert type-system behavior derived from canonical owners; literal tables replaced by derived invariants",

		Generalized: "shared typed behavior-contract templates",

		ReuseLinks: &[(
			"Common::Test::Contract::RowIntegrity",

			"Common::Notice::Container",

			crate::RelationKind::Enum::Implements,

			"row integrity contract",
		)],

		Witness: "31 test-only files deleted; literal copied tables replaced by derived counts",

		Travel: (50, 50),

		GeneticDistance: (0, 31),

		Consolidations: &[
			"one TS mirror owner + freshness gate",

			"literal operation-class table removed",

			"copied DTO/schema counts derived",
		],

		Deletions: &[
			"31 test-only files in Common (TypeScriptRegistry* 13, Channel/Test Mirror/Route/Support/fixtures 15, EnvironmentDescriptor/Test.rs)",
		],

		Owner: "embedded-tests-common-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:OntologyManifest:MaintainLeafRows",

		Name: "Migration manifest classification for Maintain leaf crates",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Substrate/Carrier/Source/Ontology/Migration/Manifest/Maintain.rs",

			"Substrate/Carrier/Source/Ontology/Migration/Modules/Maintain.rs",

			"Substrate/Carrier/Source/Ontology/Migration/Classification.rs",
		],

		Source: "7,449 migration rows with duplicate-token canonical names",

		Target: "MigrationClassification shared registry + MigrationEntryRow",

		CanonicalRestatement: "shared classification groups (Mapped_RenamePropagate_Atom_GenericInner etc.) and canonical names BuildArgument/BuildError/BuildManifest",

		Generalized: "MigrationClassification groups + path constants + RenameCertificate",

		ReuseLinks: &[
			(
				"Ontology::Migration::Entry::MigrationEntry",

				"Ontology::Migration::Classification::GROUPS",

				crate::RelationKind::Enum::DependsOn,

				"shared classification",
			),

			(
				"Ontology::Migration::Rename::RenameBatch",

				"Ontology::Migration::MigrationRegistry",

				crate::RelationKind::Enum::DependsOn,

				"rename propagation",
			),
		],

		Witness: "7,533 rows / 272 groups / 6,694 modules; 0 errors; 0 uncovered crates; 0 duplicate tokens",

		Travel: (7533, 7533),

		GeneticDistance: (0, 7533),

		Consolidations: &[
			"129 new Maintain rows classified into 7 existing groups",

			"39 applied rows advanced Mapped -> Migrated",

			"59 KindSeed marker rows in one shared Reviewed_Unchanged_Schema group",

			"20 Maintain rows reuse Reviewed_Unchanged_Container",
		],

		Deletions: &[
			"18 stale Mountain path constants/rows",

			"duplicate-token Build canonical names",

			"Water 20-crate archive pruned (612 rows, 601 consts)",

			"6 stale manifest + 19 stale module path consts",
		],

		Owner: "ontology-manifest-owner",

		FollowUps: &["task-278"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:SystemEvolution:RenamePropagation",

		Name: "Manifest-driven rename propagation and verification",

		Transformation: AlembicTransformation::Enum::Rename,

		Touched: &[
			"Substrate/Carrier/Source/Ontology/Migration/Manifest/**",

			"Element/** (128 files task-136)",

			"Element/** (59 file-token edits task-63)",
		],

		Source: "legacy ID tokens and pre-manifest names",

		Target: "typed Migration manifest + CodegenContract Definition.rs schema",

		CanonicalRestatement: "manifest-driven rename from one typed registry; Pin_Upstream exemption; PropagationMap/RenameBatch/RenameCertificate",

		Generalized: "RenameBatch/PropagationMap/RenameCertificate + CodegenContract Definition.rs",

		ReuseLinks: &[
			(
				"Ontology::Migration::Rename::PropagationMap",

				"Ontology::Migration::Manifest::Iter",

				crate::RelationKind::Enum::DependsOn,

				"single manifest",
			),

			(
				"CodegenContract::Definition",

				"Ontology::Migration::Entry::MigrationEntryRow",

				crate::RelationKind::Enum::EquivalentTo,

				"generated projection derives from manifest",
			),
		],

		Witness: "ID token residual 0 in first-party .rs/.ts; applied non-generated task-136 names covered",

		Travel: (128, 128),

		GeneticDistance: (0, 128),

		Consolidations: &[
			"26 canonical Struct_Def names from one CodegenContract schema",
		],

		Deletions: &["parallel rename tables"],

		Owner: "system-evolution-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Store:TabularDescriptorCodec",

		Name: "Tabular Descriptor over TypeDescriptor and LTF1 row codec",

		Transformation: AlembicTransformation::Enum::Generalize,

		Touched: &[
			"Substrate/Tabular/Source/Record/Descriptor.rs",

			"Substrate/Tabular/Source/Record/Codec.rs",

			"Substrate/Store/Source/**",

			"Element/Maintain/Console",

			"Element/Maintain/Provenance",

			"Element/Maintain/Generator",

			"Element/Projective/Render",

			"Element/Exchange/Atlas",

			"Element/Mountain/Reactor",

			"Element/Rest/SidePassCache",
		],

		Source: "per-family JSON encode/decode and duplicated stringly metadata fields",

		Target: "Carrier::Ontology::TypeDescriptor + Tabular Record::Codec LTF1 + Storage::Row::Digest::Typed",

		CanonicalRestatement: "Tabular Descriptor::RecordDescriptor hooks-only over one Carrier::TypeDescriptor; one typed row codec LTF1 with derived rows/digests",

		Generalized: "TypeDescriptor accessors + LTF1 row codec",

		ReuseLinks: &[
			(
				"Tabular::Record::Descriptor",

				"Carrier::Ontology::Descriptor::TypeDescriptor",

				crate::RelationKind::Enum::Implements,

				"one metadata model",
			),

			(
				"Tabular::Record::Codec",

				"Storage::Row::Digest::Typed",

				crate::RelationKind::Enum::Provides,

				"typed row/digest codec",
			),
		],

		Witness: "duplicated JSON encode/decode removed from 15+ family paths; accessors consumed across 5 crates",

		Travel: (5, 5),

		GeneticDistance: (0, 15),

		Consolidations: &[
			"one codec owner across families",

			"one descriptor metadata model across Elements",
		],

		Deletions: &[
			"15+ duplicated JSON encode/decode sites",

			"parallel stringly metadata fields",
		],

		Owner: "store-conversion-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Mountain:ProjectionAndCocoonPrune",

		Name: "Mountain canonical projection rows and Cocoon dead-handler prune",

		Transformation: AlembicTransformation::Enum::DeleteSuperseded,

		Touched: &[
			"Element/Mountain/Configuration/Source/Surface/Projection.rs",

			"Element/Mountain/Configuration/Source/ProviderLookup/Resolution/Resolution.rs",

			"Element/Mountain/Configuration/Source/**/ClaimDomain.rs",

			"Element/Mountain/Configuration/Source/**/IsEffectClaims.rs",

			"Element/Mountain/Configuration/Source/** (53 dead Cocoon handler files)",

			"Element/Mountain/Configuration/Source/FeatureAvailability/**",
		],

		Source: "4 local projection row types + 8 LazyLock caches + 53 dead Cocoon handler files + duplicate row structs",

		Target: "Carrier::Notice::SurfaceDescriptor canonical rows + EffectClaims::Claimed_Exact + Define_Notice_Kind! Container rows",

		CanonicalRestatement: "All_Rows() -> &'static [SurfaceDescriptor]; Rows_Of_Kind/Rows_Of_Family views; FeatureStatus/CapabilityStatus/FeatureCounts/FeatureReport/ProfileSelection Container rows",

		Generalized: "All_Rows/Rows_Of_Kind/Rows_Of_Family projection owner + Claimed_Exact predicate",

		ReuseLinks: &[
			(
				"Mountain::Surface::Projection::All_Rows",

				"Common::Notice::SurfaceDescriptor",

				crate::RelationKind::Enum::Provides,

				"canonical row projection",
			),

			(
				"Mountain::EffectClaims::Claimed_Exact",

				"Mountain::Lower::ClaimDomainCall",

				crate::RelationKind::Enum::Provides,

				"single exact-claim predicate",
			),
		],

		Witness: "0 local row structs/tuples/string leaks; 18 Track leaves + Lower parser share one predicate",

		Travel: (40, 40),

		GeneticDistance: (0, 53),

		Consolidations: &[
			"5 local row types removed; 5 Container Kind rows added",

			"Lower Stat reads 2 live realizations instead of 4",
		],

		Deletions: &[
			"53 dead Cocoon handler files",

			"ClaimDomain.rs",

			"IsEffectClaims.rs",

			"Resolution::Struct duplicate row",
		],

		Owner: "mountain-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Rest:CLIRegistry",

		Name: "Rest CLI verb/flag registry as one canonical projection",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Element/Rest/Configuration/Source/** CLI registry",

			"Element/Maintain/Handoff",

			"Element/Maintain/Watch",

			"Element/Maintain/Hook",

			"Element/Maintain/Export",

			"Element/Rest/Configuration/Source/Render/Prepublish",
		],

		Source: "duplicate CLI verb/flag tables and raw literals",

		Target: "one canonical typed Rest CLI registry projection",

		CanonicalRestatement: "Registry::Command/constants; prepublishOnly.sh derives from Compile_Script_Command; Maintain gate rest-cli-registry",

		Generalized: "typed CLI verb/flag registry + projection",

		ReuseLinks: &[
			(
				"Rest::CLI::Registry",

				"Maintain::Handoff",

				crate::RelationKind::Enum::Implements,

				"consumer",
			),

			(
				"Rest::CLI::Registry",

				"Rest::Render::Prepublish",

				crate::RelationKind::Enum::Generates,

				"derived script",
			),
		],

		Witness: "0 duplicate verb/flag tables; 0 remaining raw literals",

		Travel: (6, 6),

		GeneticDistance: (0, 6),

		Consolidations: &[
			"5 Maintain consumer sites + 1 generated script consumer unified",
		],

		Deletions: &["duplicate verb/flag tables", "raw literal divergence"],

		Owner: "rest-conversion-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Substrates:RecordRowUnification",

		Name: "Pulse/Factory/TestSupport/Rail record-row unification over Evidential",

		Transformation: AlembicTransformation::Enum::Deduplicate,

		Touched: &[
			"Substrate/Pulse/Source/Record/Entry.rs",

			"Substrate/Pulse/Source/Carrier.rs",

			"Substrate/Factory/Source/Report/Record.rs",

			"Substrate/TestSupport/Source/Stage.rs",

			"Substrate/Rail/Source/Descriptor.rs",

			"Substrate/Evidential/Source/Record/Row.rs",

			"Substrate/Carrier/Source/Ontology/KindSeed.rs",

			"Substrate/Carrier/Source/Ontology/Seed.rs",
		],

		Source: "duplicate Entry/Record row types and body/kind/row/from/validator definitions in Pulse/Factory/Rail",

		Target: "Evidential::Record::Row::Row + Hosted::Stage::StageRecordKind + Rail Descriptor + Carrier KindSeed",

		CanonicalRestatement: "Pulse/Factory record rows are aliases of one Evidential owner; 65 Kind markers travel through one TypeRegistry/TypeGraph seed",

		Generalized: "one printed-record row owner + Rail Guard/Ability descriptors",

		ReuseLinks: &[
			(
				"Pulse::Record::Entry",

				"Evidential::Record::Row::Row",

				crate::RelationKind::Enum::EquivalentTo,

				"row alias",
			),

			(
				"Factory::Report::Record",

				"Evidential::Record::Row::Row",

				crate::RelationKind::Enum::EquivalentTo,

				"row alias",
			),

			(
				"Substrate::KindMarker",

				"Carrier::Ontology::Registry::TypeRegistry",

				crate::RelationKind::Enum::Implements,

				"one registry seed",
			),
		],

		Witness: "65 Kind markers resolve in one Builtin_Descriptors registry; 0 duplicate model",

		Travel: (65, 65),

		GeneticDistance: (0, 65),

		Consolidations: &[
			"EntryKind/EntryRow aliases to Evidential RecordKind/Row",

			"TestSupport stage rows reuse Hosted::Stage::StageRecordKind",
		],

		Deletions: &[
			"6 duplicate files",

			"EntryBody/Validate_Entry/Entry_From",

			"duplicate body/kind/row/from/validator definitions",
		],

		Owner: "substrates-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Exchange:ContainerRowsAndWaterRetirement",

		Name: "Exchange Container rows and Element/Water archive retirement",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Exchange/**",

			"Cargo.toml",

			"pnpm-workspace.yaml",

			"Element/Common/Configuration/Source/Domain/Route/**",
		],

		Source: "8 local Exchange row shapes + Element/Water 20-crate archive",

		Target: "Carrier::Define_Container_Kind! rows + Common::Domain::Route rows",

		CanonicalRestatement: "MaterialRow/PayloadRow/DeclarationRow/CustomDialectRow/AtlasCheckRow/ConformanceCheckRow/CompatibilityCheckRow/ReadingRow on one macro; route vocabulary owned once by Common::Domain::Route",

		Generalized: "Define_Container_Kind! with typed Columns + Body payload reuse",

		ReuseLinks: &[
			(
				"Exchange::Declare::Contract::MaterialRow",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical row",
			),

			(
				"Common::Domain::Route",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical route rows",
			),
		],

		Witness: "8 Exchange Kind subjects on one macro; 0 stale field access; 0 duplicated route dimension literals",

		Travel: (8, 8),

		GeneticDistance: (0, 8),

		Consolidations: &[
			"route vocabulary/rows owned once by Common::Domain::Route",
		],

		Deletions: &[
			"Element/Water archive: 20 crates, 11,878 files",

			"duplicated route dimension literals",
		],

		Owner: "all-elements-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:SelfSolution:GenericPlaneFeed",

		Name: "Self-solution generic plane/functionality feed and TS mirror",

		Transformation: AlembicTransformation::Enum::Generalize,

		Touched: &[
			"Substrate/Carrier/Source/Ontology/SelfSolution/Description.rs",

			"Substrate/Carrier/Source/Ontology/SelfSolution/Register.rs",

			"Substrate/Carrier/Source/Ontology/SelfSolution/Seed.rs",

			"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",
		],

		Source: "three duplicated plane mapping blocks",

		Target: "Description.rs Plane_Categories/Plane_Root/Plane_Requirements/Plane_Projections/Functionality_Requirements + Extend_Register",

		CanonicalRestatement: "one Extend_Register feed consumed by Maintain validator self-solution, Gate SelfSolutionCheck and Derivation::SelfSolution; Seed Canonical_Register consumed by Rust tests, validator, gate, derivation and TS projection rows",

		Generalized: "Plane_Categories/Plane_Root/Plane_Requirements/Plane_Projections/Functionality_Requirements/Extend_Register/Extend_Register_With_Gaps",

		ReuseLinks: &[
			(
				"Carrier::Ontology::SelfSolution::Extend_Register",

				"Carrier::Ontology::SelfSolution::SelfSolutionRegister",

				crate::RelationKind::Enum::Implements,

				"shared register feed",
			),

			(
				"TS:Ontology/SelfSolution.ts",

				"Rust:Carrier::Ontology::SelfSolution",

				crate::RelationKind::Enum::EquivalentTo,

				"canonical names mirrored 1:1",
			),
		],

		Witness: "1 shared extension function replaces 3 duplicated mapping blocks; 0 parallel registries; TS mirror 705 lines + ~30 constructors; canonical seed 17 TypeDescriptors + 21 relations + 65 required Containers + 57 projections + 6 realizations; coverage 65/65 base, parity 10/10, 6 conformances",

		Travel: (65, 65),

		GeneticDistance: (0, 3),

		Consolidations: &[
			"one Extend_Register feed for validator, gate and derivation",

			"one canonical seed for tests, validator, gate, derivation and TS rows",

			"SystemDescriptor expanded to every type/module/function/build/product/test/doc/agent/task scope (task-189)",
		],

		Deletions: &["3 duplicated mapping blocks"],

		Owner: "self-solution-owner",

		FollowUps: &["task-190"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Config:EnvironmentVocabularyAndRegions",

		Name: "Environment vocabulary owner and generated-region splice",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Substrate/Hosted/Source/Environment/Vocabulary.rs",

			"Substrate/Hosted/Source/Template/EnvironmentLayerDescriptor.rs",

			"Substrate/Hosted/Source/Text/Region.rs",

			"Element/Maintain/Configuration/Source/Format/Exclusion/Project.rs",

			".vscode/land-config.json",

			"rustfmt.toml",

			".vscode/settings.json",

			".gitignore",
		],

		Source: "duplicate 83-row inventory table, local derived-key list and 4 old Format walk helper files",

		Target: "Hosted::Environment::Vocabulary + Hosted::Text::Region::Fn + Format::Exclusion::Project::Fn",

		CanonicalRestatement: "one typed vocabulary owner for env-name classes; Template::EnvironmentLayerDescriptor owns only env-layer rows; Region::Fn splices 6 generated regions in 4 files; Format walk predicates reuse one 53-rule descriptor",

		Generalized: "Environment::Vocabulary (Registry::Find, External_Rows, Derived_Rows, Classify/Known/Validate) + Text::Region::Fn + Format::Exclusion::Project::Fn",

		ReuseLinks: &[
			(
				"Hosted::Environment::Vocabulary",

				"Hosted::Environment::Registry",

				crate::RelationKind::Enum::DependsOn,

				"one vocabulary owner",
			),

			(
				"Hosted::Text::Region::Fn",

				".vscode/land-config.json",

				crate::RelationKind::Enum::Generates,

				"generated-region splice",
			),
		],

		Witness: "83 inventory rows authored once; 4 derived keys authored once; splice owner 1 -> 6 uses; vocabulary owner 1 -> 3 consumers",

		Travel: (32, 32),

		GeneticDistance: (0, 83),

		Consolidations: &[
			"Template inventory 83 rows deleted",

			"local derived-key list deleted",

			"4 old Format walk helper files deleted",
		],

		Deletions: &[
			"Template inventory 83 rows",

			"local derived-key list",

			"4 old Format walk helper files",
		],

		Owner: "config-projections-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Carrier:ContractModel",

		Name: "Shared typed behavior-contract helpers (ContractModel)",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Substrate/Carrier/Source/ContractModel.rs",

			"Substrate/*/Test/** (18 modules)",

			"Substrate/Carrier/Source/Library.rs",
		],

		Source: "repeated per-file BTreeSet round-trip loops, ad-hoc absence/ownership/measurement assertions and law labels",

		Target: "Carrier::ContractModel (9 generic helpers)",

		CanonicalRestatement: "one canonical owner for closed-family round-trip, absence, replace-by-key ownership, bounded capacity, measurement additivity, coverage monotonicity, projection round-trip and held-law coverage; 18 Source-adjacent Substrate test modules consume it",

		Generalized: "9 generic behavior-contract helpers + Emit_Held_Law_Rows_* + Contract_Coverage/Contract_Law_Coverage generated from Define_Closed_Module metadata (29 canonical families) + FunctionalityRegistry->TypeRegistry projection",

		ReuseLinks: &[
			(
				"Carrier::ContractModel::Row_Integrity",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"generic contract helper",
			),

			(
				"Carrier::ContractModel",

				"Substrate::Test::Contract",

				crate::RelationKind::Enum::Provides,

				"18 consumers",
			),
		],

		Witness: "1 owner, 29 closed families covered procedurally, 5 required contract laws, 1 Maintain functionality-registry validator/gate integration, 18 consumers; 6 source-text/snapshot tests rewritten to typed behavior and 6 pruned to Maintain validator task-284",

		Travel: (29, 29),

		GeneticDistance: (0, 29),

		Consolidations: &[
			"repeated per-file round-trip/absence/ownership/measurement assertions folded into one owner",

			"local closed-family loops/lists deleted in 18 tests",

			"6 source-text/snapshot tests rewritten to typed behavior",
		],

		Deletions: &[
			"ad-hoc assertion loops and law labels",

			"per-test family lists",

			"6 redundant source-scan/generated-artifact tests",
		],

		Owner: "embedded-tests-substrate-owner",

		FollowUps: &["task-284"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Mountain:WiringDescriptor",

		Name: "Mountain Wiring graph descriptor owner",

		Transformation: AlembicTransformation::Enum::Deduplicate,

		Touched: &[
			"Element/Mountain/Configuration/Source/Wiring/Descriptor.rs",

			"Element/Mountain/Configuration/Source/Wiring/Constants.rs",

			"Element/Mountain/Configuration/Source/Topology.rs",

			"Element/Mountain/Configuration/Source/Atlas/AtlasNodes.rs",
		],

		Source: "9 node-name string literals + 15 edge declarations + hand-written Atlas node/edge text (25 lines)",

		Target: "Element/Mountain/Configuration/Source/Wiring/Descriptor.rs",

		CanonicalRestatement: "closed NodeKind/EdgeKind families via Define_Closed_Module!, NodeRow=Row<WiringNodeKind>/EdgeRow=Row<WiringEdgeKind> Container rows from const NODES/EDGES typed bodies, Vocabulary_Node(s)/Vocabulary_Connection(s) projection to Compositional graph vocabulary, Atlas_Text() projection",

		Generalized: "Wiring Descriptor canonical row owner + Vocabulary projection + Atlas_Text",

		ReuseLinks: &[
			(
				"Mountain::Wiring::Descriptor::NODES",

				"Compositional::Graph::Vocabulary",

				crate::RelationKind::Enum::MapsTo,

				"shared graph vocabulary",
			),

			(
				"Mountain::Wiring::Descriptor::Atlas_Text",

				"Mountain::Atlas::AtlasNodes::NODES",

				crate::RelationKind::Enum::Generates,

				"checked-in projection",
			),
		],

		Witness: "0 duplicate literals; Topology::Nodes/Connections project rows; AtlasNodes::NODES byte-equal to Atlas_Text()",

		Travel: (3, 3),

		GeneticDistance: (0, 9),

		Consolidations: &[
			"9 node-name literals + 15 edge declarations + 25 lines Atlas text consolidated into one row owner",
		],

		Deletions: &[
			"duplicate Wiring::Constants graph literals",

			"parallel Topology node/connection lists",
		],

		Owner: "mountain-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:SelfSolution:DerivationReuse",

		Name: "SelfSolution derivation/catalog/gate reuse of existing machinery",

		Transformation: AlembicTransformation::Enum::Reuse,

		Touched: &[
			"Element/Maintain/Configuration/Source/GeneratorRegistry.rs",

			"Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs",

			"Element/Maintain/Configuration/Source/Gate/Check/SelfSolution.rs",
		],

		Source: "authored behaviour adapter for Maintain.SelfSolution derivation/catalog rows",

		Target: "existing derivation/catalog/claims/Functionality auto-projection machinery",

		CanonicalRestatement: "GeneratorRegistry::Derivations() row Maintain.SelfSolution and Derivation::Catalog Behavior/Run_SelfSolution reuse existing derivation/catalog/claims/Functionality auto-projection machinery; one gate anchor SelfSolutionCheck shared by Gate::Checks, Claims and VerificationMatrix",

		Generalized: "one Derivation domain consumed by Catalog Run/Emit and Functionality claims",

		ReuseLinks: &[
			(
				"Maintain::Derivation::SelfSolution",

				"Maintain::Derivation::Catalog",

				crate::RelationKind::Enum::Implements,

				"one derivation domain",
			),

			(
				"Maintain::Gate::SelfSolutionCheck",

				"Maintain::VerificationMatrix::contract.self-solution",

				crate::RelationKind::Enum::References,

				"shared gate anchor",
			),
		],

		Witness: "ID/Version/Producer/Source/Inputs match domain constants and GeneratorRegistry ledger fields 1:1; 0 parallel registries; 0 duplicated mapping blocks",

		Travel: (2, 2),

		GeneticDistance: (0, 2),

		Consolidations: &["one Derivation domain and one gate anchor"],

		Deletions: &["duplicated mapping blocks"],

		Owner: "self-solution-owner",

		FollowUps: &["task-244"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:TypeScript:SyntacticSummaryRows",

		Name: "Syntactic model/summary rows and TS SessionScope/URIScheme reuse",

		Transformation: AlembicTransformation::Enum::Generalize,

		Touched: &[
			"Substrate/Syntactic/Source/Model/**",

			"Substrate/Syntactic/Source/Summary/**",

			"Substrate/Syntactic/Source/Carrier.rs (deleted)",

			"Substrate/Syntactic/Test/**",

			"Element/Common/TypeScript/Function/SessionScope.ts",

			"Element/Common/TypeScript/Function/URIScheme.ts",
		],

		Source: "per-model summary projection structs and a parallel Syntactic Carrier projection",

		Target: "one Container<SummaryKind> + Link projections; 10 uniform Syntactic model/summary Container rows",

		CanonicalRestatement: "all 10 Syntactic model/summary rows uniform Container<Kind> with New(Body) constructors and Body access; Model::Source inherent methods folded to canonical Check/Check_All/Collisions/Find; SessionScope/URIScheme reuse CreateContainer/Container<Kind>",

		Generalized: "one Summary row owner + CreateContainer pattern + URI components wire DTO codec pair",

		ReuseLinks: &[
			(
				"Syntactic::Summary::Row",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"uniform row",
			),

			(
				"TS:SessionScope/URIScheme",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::MapsTo,

				"cross-language row pattern",
			),
		],

		Witness: "0 new parallel tables/registries; -1 parallel projection file; +4 canonical row kinds; summary JSON round-trip literal replaced by identity/links/Validate behavior",

		Travel: (10, 10),

		GeneticDistance: (0, 10),

		Consolidations: &[
			"one Summary row owner",

			"Model::Source methods folded to canonical free functions",
		],

		Deletions: &[
			"Substrate/Syntactic/Source/Carrier.rs parallel projection",

			"summary JSON round-trip literal",
		],

		Owner: "ts-core-followup-owner",

		FollowUps: &["task-272"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Tests:GeneratorLiteralPrune",

		Name: "Generator-emitted literal fixtures pruned to owner contracts",

		Transformation: AlembicTransformation::Enum::Condense,

		Touched: &[
			"Element/Maintain/Configuration/Source/CodegenContract/Render.rs",

			"Element/Maintain/Configuration/Source/CodegenValueConverters/ValueConverters.rs",

			"Element/Maintain/Configuration/Source/CodegenContract/Tests.rs",

			"Element/Maintain/Test/Validate.rs",
		],

		Source: "generator-emitted literal round-trip fixtures and literal profile counts 39/48",

		Target: "generator freshness gate + canonical consumer/DTO contracts + Common::Domain::Route::Profiles::Const",

		CanonicalRestatement: "literal round-trip fixtures pruned; behavior owned by generator freshness gate and canonical consumer/DTO contracts with negative controls in CodegenContract/Tests.rs; route test derives profile count from canonical owner",

		Generalized: "single owner per schema/round-trip behavior + derived profile count",

		ReuseLinks: &[
			(
				"Maintain::CodegenContract::Tests",

				"Maintain::CodegenContract::Render",

				crate::RelationKind::Enum::Checks,

				"freshness + negative controls",
			),

			(
				"Maintain::Test::Validate",

				"Common::Domain::Route::Profiles::Const",

				crate::RelationKind::Enum::DependsOn,

				"derived count",
			),
		],

		Witness: "no emitted #[cfg(test)]/mod Test; footer ordering after last item; profile count derived",

		Travel: (2, 2),

		GeneticDistance: (0, 4),

		Consolidations: &[
			"per-artifact literal snapshots removed",

			"literal profile count derived",
		],

		Deletions: &[
			"generator-emitted literal round-trip fixtures",

			"literal 39/48 profile counts",
		],

		Owner: "tests-behavior-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Store:MetadataCodecAndCertificate",

		Name: "Store metadata codec owner and SelfSolutionCertificate Derived kind",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Substrate/Tabular/Source/Record/Codec.rs",

			"Substrate/Store/Source/Foundation/Metadata.rs",

			"Substrate/Store/Source/Derived/**",

			"Substrate/Hosted/Source/Derivation",

			"Element/Maintain/Configuration/Source/Facts",

			"Element/Maintain/Configuration/Source/Knowledge",

			"KnowledgeCore",
		],

		Source: "internal JSON encode/decode in metadata/derived/stage cache",

		Target: "Tabular Record::Codec Encode_Value/Decode_Value + Family::Codec + Derived SelfSolutionCertificate kind",

		CanonicalRestatement: "one metadata row codec owner + one family row codec owner + one derived-kind registry (Kind::All 20); SelfSolutionCertificate is one Derived Container subject reusing Kind/Schema/Codec/Publish + Catalog Emit memoized Outcome",

		Generalized: "Encode_Value/Decode_Value external-JSON<->LTF1 bridge + Family::Codec + SelfSolutionCertificate Derived kind",

		ReuseLinks: &[
			(
				"Tabular::Record::Codec",

				"Store::Foundation::Metadata",

				crate::RelationKind::Enum::Implements,

				"one metadata codec",
			),

			(
				"Store::Derived::SelfSolutionCertificate",

				"Store::Derived::Publish",

				crate::RelationKind::Enum::Implements,

				"one derived kind",
			),
		],

		Witness: "internal JSON encode/decode sites in Store reduced to codec fallbacks + explicit external outputs; zero new tables outside Tabular Derived; zero new registries",

		Travel: (6, 6),

		GeneticDistance: (0, 15),

		Consolidations: &[
			"one metadata codec reused by Store metadata, derived metadata, stage cache, Maintain Facts/Knowledge, KnowledgeCore ingest/claim/clock",
		],

		Deletions: &["legacy internal JSON encode/decode paths"],

		Owner: "store-conversion-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Carrier:ContractCoverageGeneration",

		Name: "Procedural closed-family contract coverage from Define_Closed_Module metadata",

		Transformation: AlembicTransformation::Enum::Generate,

		Touched: &[
			"Substrate/Carrier/Source/ContractModel.rs",

			"Substrate/*/Test/** (18 modules)",

			"Element/Maintain/Configuration/Source/Functionality",

			"Element/Factory",

			"Element/Lexeme",

			"Element/Store",

			"Element/Projective",

			"Substrate/Connective",

			"Substrate/Tabular",
		],

		Source: "local closed-family loops/lists and 6 source-text/snapshot tests",

		Target: "Carrier::ContractModel generated closed-family contract rows/coverage + FunctionalityRegistry->TypeRegistry projection",

		CanonicalRestatement: "ContractModel generates closed-family contract rows/coverage from Define_Closed_Module metadata (29 canonical families across core Carrier/Ontology/Functionality) and FunctionalityRegistry->TypeRegistry projection; Contract_Coverage/Contract_Law_Coverage emitted in Maintain functionality-registry Validate/Gate; 18 tests consume generated coverage",

		Generalized: "Contract_Coverage/Contract_Law_Coverage + generated contract rows",

		ReuseLinks: &[
			(
				"Carrier::ContractModel::Contract_Coverage",

				"Carrier::ClosedFamilyModel::Define_Closed_Module",

				crate::RelationKind::Enum::DependsOn,

				"generated from closed-family metadata",
			),

			(
				"Carrier::ContractModel::Contract_Coverage",

				"Maintain::Functionality::Validate",

				crate::RelationKind::Enum::Provides,

				"Maintain validator/gate integration",
			),
		],

		Witness: "29 closed families covered procedurally, 5 required contract laws, 1 Maintain validator/gate integration, 18 consumers; 6 source-text/snapshot tests rewritten to typed behavior and 6 pruned to Maintain validator task-284",

		Travel: (29, 29),

		GeneticDistance: (0, 29),

		Consolidations: &[
			"local closed-family loops deleted in 18 tests",

			"6 source-text/snapshot tests rewritten to typed behavior",
		],

		Deletions: &[
			"per-test family lists",

			"6 redundant source-scan/generated-artifact tests",
		],

		Owner: "embedded-tests-substrate-owner",

		FollowUps: &["task-284"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:FunctionalityInversion",

		Name: "Maintain Functionality Catalog/Claims claim view over registry metadata",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Element/Maintain/Configuration/Source/Functionality/Catalog.rs",

			"Element/Maintain/Configuration/Source/Functionality/Claims.rs",

			"Element/Maintain/Configuration/Source/Registry",

			"Element/Maintain/Configuration/Source/GeneratorRegistry.rs",

			"Element/Maintain/Configuration/Source/Gate/Checks",

			"Element/Maintain/VerificationMatrix/Source/Registry.rs",
		],

		Source: "authored tables duplicating metadata with Functionality/Ontology descriptors",

		Target: "Maintain::Functionality::{Catalog, Claims} over Registry rows + GeneratorRegistry + Gate::Checks + VerificationMatrix",

		CanonicalRestatement: "one claim/descriptor view over Registry::Validators/Derivation_Gates/Codegen_Verbs, GeneratorRegistry::Generators/Derivations, Gate::Checks::All, VerificationMatrix::Registry::Rows/Gaps; Claims::Validate_All refuses duplicate (Kind,Subject) claims and unresolved gate anchors",

		Generalized: "Catalog/Claims claim view + Functionality auto-projection",

		ReuseLinks: &[
			(
				"Maintain::Functionality::Catalog",

				"Maintain::GeneratorRegistry",

				crate::RelationKind::Enum::DependsOn,

				"generator/derivation rows",
			),

			(
				"Maintain::Functionality::Claims",

				"Maintain::Gate::Checks",

				crate::RelationKind::Enum::DependsOn,

				"gate anchors",
			),
		],

		Witness: "Catalog covers Validators 56, Derivation_Gates 17, Codegen_Verbs 26, Generators 37, Derivations 24, Gate::Checks 48, Verification Rows 91, Gaps 0; 0 duplicate claims",

		Travel: (8, 8),

		GeneticDistance: (0, 8),

		Consolidations: &["one claim/descriptor view over 8 registry families"],

		Deletions: &["duplicated metadata tables (behaviour adapters remain)"],

		Owner: "all-maintain-owner",

		FollowUps: &["task-244", "task-245", "task-246"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Common:IPCChannelRows",

		Name: "Common IPC Channel/SkyEvent/Route tables projected into Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

			"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",

			"Element/Common/Configuration/Source/Workbench/IPC/Route.rs",

			"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/**",
		],

		Source: "literal IPC channel/SkyEvent tables",

		Target: "Notice<ChannelSubject> row projection from DefineChannels!/DefineSkyEvents! + Link<Routes>/Facet rows",

		CanonicalRestatement: "DefineChannels! emits procedural Notice<ChannelSubject> rows (ChannelKind::WindIpc, ChannelId=variant, Wire, Priority, Direction, Table/Route metadata) and Link<Routes>/Facet rows for Channel::Route::{Alias,Predicate,Tier,Swallow,StockChannel,Pinned}; DefineSkyEvents! emits Rows() with ChannelKind::SkyEvent reusing Channel::Row",

		Generalized: "DefineChannels!/DefineSkyEvents! row projections + Channel::Row",

		ReuseLinks: &[
			(
				"Common::Workbench::IPC::DefineChannels",

				"Carrier::ContainerSchema::Channel",

				crate::RelationKind::Enum::Generates,

				"Notice<ChannelSubject> rows",
			),

			(
				"Common::Workbench::IPC::DefineSkyEvents",

				"Carrier::ContainerSchema::Channel",

				crate::RelationKind::Enum::Generates,

				"SkyEvent rows reuse Channel::Row",
			),
		],

		Witness: "Channel.rs stabilized/restored; row projection emitted from macros preserving source literal rows",

		Travel: (2, 2),

		GeneticDistance: (0, 2),

		Consolidations: &["channel/SkyEvent tables emitted as Container rows"],

		Deletions: &["hand-maintained row lists"],

		Owner: "substrate-conversion-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Elements:VineAirGroveWaterRows",

		Name: "Vine/Water/Air/Grove/Exchange remaining rows to Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Vine/Source/Route",

			"Element/Vine/Source/Boundary",

			"Element/Vine/Source/Transfer",

			"Element/Water/Source/Policy",

			"Element/Water/Source/Events",

			"Element/Water/Source/Coverage",

			"Element/Water/Source/Schema",

			"Element/Water/Source/Flow",

			"Element/Water/Source/Configurator",

			"Element/Air/Source/ApplicationState",

			"Element/Air/Source/Indexing",

			"Element/Air/Source/HealthCheck",

			"Element/Grove/Source/Binary",

			"Element/Grove/Source/Host",

			"Element/Grove/Source/WASM",

			"Element/Grove/Source/Transport",

			"Element/Grove/Source/Protocol",

			"Element/Grove/Source/Services",

			"Element/Exchange/Source/Declare",

			"Element/Exchange/Source/Checks",

			"Element/Exchange/Source/Dialects",

			"Element/Exchange/Source/Recurse",
		],

		Source: "remaining Element identity-bearing domain rows and wire DTOs",

		Target: "Carrier/Common Container rows with Kind subjects; external wire DTOs preserved as boundary payloads",

		CanonicalRestatement: "Vine Route::Record/Boundary::Summary, Water Policy/Events/Coverage/Schema/Flow/Configurator rows, Air internal rows, Grove internal rows, Exchange rows converted to Container rows; Route::Policy and Transfer::Stat::Field classified as const Copy descriptor/value payloads (Atoms); Air/Grove external wire DTOs kept verbatim as boundary payloads",

		Generalized: "Define_Container_Kind! + Body payload reuse + atom classification",

		ReuseLinks: &[
			(
				"Vine::Route::Record",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical row",
			),

			(
				"Air::ApplicationState",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"internal rows",
			),

			(
				"Grove::Host::WASM",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"internal rows",
			),
		],

		Witness: "0 stale field access; wire DTOs verbatim; route vocabulary owned once by Common::Domain::Route",

		Travel: (5, 5),

		GeneticDistance: (0, 5),

		Consolidations: &[
			"Exchange 8 rows on one macro; Vine/Air/Grove internal rows unified",
		],

		Deletions: &["local domain row structs"],

		Owner: "all-elements-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Mountain:DomainRecordsAndDiagnostics",

		Name: "Mountain ApplicationState/Debug/Keybinding rows and RPC measurement rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Mountain/Configuration/Source/ApplicationState/**",

			"Element/Mountain/Configuration/Source/RPC/ReactorRPC/**",

			"Element/Mountain/Configuration/Source/Debug",

			"Element/Mountain/Configuration/Source/Keybinding",

			"Element/Mountain/Configuration/Source/ExtensionState/**",

			"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugSessionEntry.rs",

			"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/ResolvedKeybindingStamp.rs",
		],

		Source: "ApplicationState DTO/State rows, RPC diagnostics structs, Debug/Keybinding/ExtensionState entries",

		Target: "Container rows (ApplicationState domain records, measurement rows for RPC diagnostics/observation) with wire DTOs verbatim",

		CanonicalRestatement: "ApplicationState domain records -> Container rows; RPC ReactorRPC diagnostics/observation -> Container measurement rows (ContainerMeasure/ContainerCount); external wire DTOs kept verbatim; Debug/Keybinding/ExtensionState entries -> Container rows; DebugSessionEntryFields {SessionID, DebugType, SideCarIdentifier, ChildPID} + DebugSessionEntryKind Container row with StdinSender moved to a side session-channel map keyed by SessionID; ResolvedKeybindingStamp Container row; ~32 consumer files migrated (.Body)",

		Generalized: "Container rows + ContainerMeasure measurement rows",

		ReuseLinks: &[
			(
				"Mountain::RPC::ReactorRPC::Diagnostics",

				"Carrier::MeasureModel::ContainerMeasure",

				crate::RelationKind::Enum::Implements,

				"measurement rows",
			),

			(
				"Mountain::ApplicationState::Records",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"domain records",
			),
		],

		Witness: "wire DTOs verbatim; operational mechanisms reused; 0 stale row shapes; DebugSessionEntry StdinSender side map preserves drop shutdown semantics; ResolvedKeybindingStamp row converted; ~32 consumers migrated",

		Travel: (5, 5),

		GeneticDistance: (0, 5),

		Consolidations: &[
			"one Container row owner for ApplicationState/Debug/Keybinding/ExtensionState records",

			"DebugSessionEntry/ResolvedKeybindingStamp rows converted; StdinSender moved to side session-channel map keyed by SessionID",
		],

		Deletions: &[
			"local row structs",

			"inline StdinSender field in DebugSessionEntry row",
		],

		Owner: "mountain-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Substrates:DomainStructsToRows",

		Name: "Substrate domain structs converted to canonical Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Substrate/Constructive/Source/**",

			"Substrate/Projective/Source/**",

			"Substrate/Composite/Source/**",

			"Substrate/Factory/Source/**",

			"Substrate/Eliminate/Source/**",

			"Substrate/Contract/Source/**",

			"Substrate/Options/Source/**",

			"Substrate/Lexical/Source/**",

			"Substrate/Compositional/Source/**",

			"Substrate/Operational/Source/**",
		],

		Source: "domain structs in 10 Substrate crates",

		Target: "canonical Carrier Container rows",

		CanonicalRestatement: "domain structs converted to Container rows with Kind subjects; Compositional graph structs and Operational activation vocabulary on canonical rows",

		Generalized: "Carrier Container row constructor",

		ReuseLinks: &[(
			"Substrate::DomainStructs",

			"Carrier::ContainerSchema::Container",

			crate::RelationKind::Enum::Implements,

			"canonical rows",
		)],

		Witness: "0 duplicate row shapes; consumers migrated",

		Travel: (10, 10),

		GeneticDistance: (0, 10),

		Consolidations: &[
			"10 Substrate crates domain structs unified on Container rows",
		],

		Deletions: &["domain struct bodies replaced by Container rows"],

		Owner: "substrates-followup-owner",

		FollowUps: &["task-291"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:BuildRouteAndDimensions",

		Name: "Build route counts derived from Common::Domain::Route and Wind route-dimension TS emitted",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Element/Maintain/Test/Build/Route/**",

			"Element/Maintain/Test/Build/Route.rs",

			"Element/Common/Configuration/Source/Domain/Route/**",

			"Element/Wind route-dimension TS",

			"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor.rs",

			"Element/Maintain/Configuration/Source/Format/Exclusion",
		],

		Source: "literal profile count 39 and hand-written route-dimension TS",

		Target: "Common::Domain::Route::{Routes,Presets,Profiles,Overlays} + RouteShell::{Table,Row,Project} + Route::Project::Dimension_TypeScript",

		CanonicalRestatement: "Maintain Build/Resolution/Route/Parse::Tables::Fn direct projection; test derives 48 profiles from canonical owner; Wind route-dimension TS emitted from Route::Project::Dimension_TypeScript; EnvironmentLayerDescriptor/Exclusion negative controls",

		Generalized: "Route::Project::Dimension_TypeScript + derived counts + negative controls",

		ReuseLinks: &[
			(
				"Maintain::Build::Route::Parse::Tables",

				"Common::Domain::Route",

				crate::RelationKind::Enum::DependsOn,

				"direct projection",
			),

			(
				"Wind::RouteDimensions",

				"Common::Domain::Route::Project::Dimension_TypeScript",

				crate::RelationKind::Enum::Generates,

				"emitted TS",
			),
		],

		Witness: "route profile count derived from canonical owner; 0 hand-written route-dimension mirrors",

		Travel: (2, 2),

		GeneticDistance: (0, 2),

		Consolidations: &["one route owner for test counts + TS projection"],

		Deletions: &[
			"literal 39/48 counts",

			"hand-written Wind route-dimension TS",
		],

		Owner: "build-system-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:TypeScript:BoundaryAndOwnershipRows",

		Name: "Boundary and ObjectOwnership rows converted to Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Substrate/Boundary/Source/**",

			"Element/Common/Configuration/Source/ObjectOwnershipRegistry/**",

			"Element/Common/Configuration/Source/ProviderRegistration/**",

			"Element/Common/TypeScript/Generated/**",
		],

		Source: "Boundary Limit/Error/Diagnostic structs and ObjectOwnershipRegistry Entry/Receipt/Rejection rows",

		Target: "Carrier Container rows + TS mirror rows",

		CanonicalRestatement: "Boundary Limit/Error/Diagnostic rows and ObjectOwnershipRegistry Entry/Receipt/Rejection rows + ProviderRegistration converted to Container rows; consumers/tests migrated",

		Generalized: "Container row + TS mirror",

		ReuseLinks: &[
			(
				"Boundary::Limit/Error/Diagnostic",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical rows",
			),

			(
				"Common::ObjectOwnershipRegistry",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical rows",
			),
		],

		Witness: "consumers/tests migrated; 0 stale row shapes",

		Travel: (2, 2),

		GeneticDistance: (0, 2),

		Consolidations: &[
			"Boundary + ObjectOwnership rows on canonical Container rows",
		],

		Deletions: &["local row structs"],

		Owner: "ts-core-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:RenameVerifyAndFreshnessTooling",

		Name: "Manifest-driven rename/verify generator, Validate gates and projection freshness",

		Transformation: AlembicTransformation::Enum::Generate,

		Touched: &[
			"Substrate/Carrier/Source/Ontology/Migration/Rename.rs",

			"Element/Maintain/Configuration/Source/Rename",

			"Element/Maintain/Configuration/Source/Validate/Check",

			"Element/Maintain/Configuration/Source/CodegenContract/Definition.rs",

			"Element/** (128 files task-136, 59 edits task-63)",
		],

		Source: "hand rename/verification and unvalidated generated projections",

		Target: "Migration/Rename.rs typed rows + manifest-driven generator + Maintain gates",

		CanonicalRestatement: "PropagationMap/RenameBatch/RenameCertificate rows over one Migration manifest; rename/verify generator emits changed files + propagation map + statuses; Validate gates enforce acronym casing, manifest status vs declaration drift, module-scoped inner-name uniqueness, generated-projection freshness with Pin_Upstream exemption",

		Generalized: "PropagationMap/RenameBatch/RenameCertificate + rename/verify generator + Validate gates",

		ReuseLinks: &[
			(
				"Ontology::Migration::Rename::RenameBatch",

				"Ontology::Migration::MigrationRegistry",

				crate::RelationKind::Enum::DependsOn,

				"one manifest",
			),

			(
				"Maintain::Validate::GeneratedProjectionFreshness",

				"Maintain::CodegenContract::Definition",

				crate::RelationKind::Enum::Checks,

				"freshness + Pin_Upstream",
			),
		],

		Witness: "manifest 7,533 rows/272 groups; ID token residual 0; freshness gate + Pin_Upstream exemption",

		Travel: (4, 4),

		GeneticDistance: (0, 4),

		Consolidations: &[
			"one manifest-driven rename/verify generator + one freshness gate",
		],

		Deletions: &["parallel rename tables", "stale generated projections"],

		Owner: "system-evolution-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:BuildLeafCrates",

		Name: "Maintain Build leaf crates classified and converted",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Maintain/BuildArgument/Source/**",

			"Element/Maintain/BuildEnvironment/Source/**",

			"Element/Maintain/BuildError/Source/**",

			"Element/Maintain/BuildFallback/Source/**",

			"Element/Maintain/BuildManifest/Source/**",

			"Element/Maintain/BuildVariable/Source/**",

			"Element/Maintain/BuildTarget/Source/**",
		],

		Source: "unclassified Maintain Build leaf crate row/model types",

		Target: "Carrier Container rows / build mechanism descriptors + manifest rows",

		CanonicalRestatement: "six Build leaf crates + BuildTarget classified as Container rows / typed value atoms / build mechanism descriptors; manifest rows updated with shared classification groups",

		Generalized: "Carrier Container rows + Migration classification",

		ReuseLinks: &[
			(
				"Maintain::BuildLeaf",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"Container rows/atoms",
			),

			(
				"Maintain::BuildLeaf",

				"Ontology::Migration::Classification::GROUPS",

				crate::RelationKind::Enum::DependsOn,

				"shared classification",
			),
		],

		Witness: "manifest rows 7,453 with 0 duplicate tokens; atoms covered by module rows; 0 new groups",

		Travel: (7, 7),

		GeneticDistance: (0, 7),

		Consolidations: &["Build leaf rows classified into shared groups"],

		Deletions: &["duplicate-token canonical names"],

		Owner: "build-system-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Tests:DocsAndAnchorsPropagation",

		Name: "VerificationMatrix anchors and generated docs propagated from canonical owners",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Element/Maintain/VerificationMatrix/**",

			"Documentation/GitHub/**",

			"Documentation/GitHub/EnvironmentVariables.md",

			"Documentation/GitHub/ContainerCarrierAlgebra.md",

			"Documentation/Manual/Reactor.md",

			"Element/Mountain/README.md",

			"docs Alembic owner/benchmark units",
		],

		Source: "stale anchors/references after conversions (Water archive, pruned tests, route tables, env vars, SelfSolution, CommandDescriptor, Alembic owner)",

		Target: "VerificationMatrix anchors + generated GitHub docs + owner index",

		CanonicalRestatement: "anchors/registry rows and generated docs propagated from canonical owners; EnvironmentVariables.md tables regenerated from EnvironmentDescriptor; route table anchors (48 profiles); pruned test anchors removed; CommandDescriptor anchored; AlembicModel owner, Alembic laws A1-A8 (law count 28->36) and travel/genetic-distance benchmark units documented and anchored (task-288); functionality-registry validator + FunctionalityRegistryCheck gate anchors (task-302); CommandRuntime docs refreshed (ContainerCarrierAlgebra, Manual/Reactor, Mountain README; task-323)",

		Generalized: "VerificationMatrix anchors + generated doc tables",

		ReuseLinks: &[(
			"VerificationMatrix::Registry",

			"canonical owners",

			crate::RelationKind::Enum::References,

			"anchors reference canonical owners",
		)],

		Witness: "0 dangling anchors for pruned tests; docs regenerated from descriptors; Alembic owner/A1-A8/benchmark anchors landed (task-288); functionality-registry validator + gate anchors (task-302); route anchors 48 profiles (task-205); CommandRuntime docs refreshed with 0 stale deleted-path claims (task-323)",

		Travel: (13, 13),

		GeneticDistance: (0, 13),

		Consolidations: &[
			"generated docs tables from descriptors",

			"Alembic owner, A1-A8 laws and benchmark units propagated to docs/anchors/owner index",
		],

		Deletions: &["stale anchors and references", "28-law statements"],

		Owner: "tests-docs-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:FeatureCoreAndCommandRows",

		Name: "Product feature, capability and command registry rows to Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Common/Configuration/Source/Domain/FeatureAvailability/**",

			"Element/Common/Configuration/Source/Generated/FeatureCore/**",

			"Element/Mountain/Configuration/Source/Command/Registry/**",

			"Element/Mountain/Configuration/Source/Command/{Bootstrap,Keybinding,LanguageFeature,SourceControlManagement,TreeView}/**",

			"Element/Common/Configuration/Source/Surface/Projection.rs",
		],

		Source: "product feature/claim/command registry rows",

		Target: "Notice/Container rows with typed Facets + Requires/Provides/Implements Links",

		CanonicalRestatement: "FeatureAvailability + FeatureCore manifest -> Notice/Container rows with typed Facets and Links; Mountain Command::Registry + Command contributions -> Notice<CommandKind> rows; Surface::Projection stays canonical",

		Generalized: "Container rows + typed Facets + Link<R>",

		ReuseLinks: &[
			(
				"Common::Domain::FeatureAvailability",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"feature rows",
			),

			(
				"Mountain::Command::Registry",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"command rows",
			),
		],

		Witness: "product feature/claim/command rows on canonical Container rows; 0 parallel tables",

		Travel: (5, 5),

		GeneticDistance: (0, 5),

		Consolidations: &[
			"one Container row model for feature/command/surface product rows",
		],

		Deletions: &["local product row structs"],

		Owner: "product-plane-owner",

		FollowUps: &["task-177", "task-220"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:SharedProjectionEmitter",

		Name: "One shared Maintain Container-row projection emitter",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Element/Maintain/DeriveTransport/Source/Transport/Project/Projection.rs",

			"Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs",

			"Element/Maintain/CodegenProtocol/Source/Protocol/**",
		],

		Source: "duplicate local Pool implementations in Container-row generators",

		Target: "one shared Maintain projection emitter",

		CanonicalRestatement: "Pool const string pool + packed u16 columns, Rust_String/TS_String, TS_Container_Import promoted to one shared projection owner; DeriveTransport imports it; duplicate local Pools migrated",

		Generalized: "shared Container-row projection emitter",

		ReuseLinks: &[(
			"Maintain::DeriveTransport::Projection",

			"Maintain::Generator::Projection",

			crate::RelationKind::Enum::Provides,

			"one emitter",
		)],

		Witness: "one emitter; duplicate local Pool implementations removed",

		Travel: (2, 2),

		GeneticDistance: (0, 2),

		Consolidations: &[
			"one shared projection emitter for all Container-row generators",
		],

		Deletions: &["duplicate local Pool implementations"],

		Owner: "maintain-projection-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Config:FormatCheckAndEnvironmentDerivation",

		Name: "Format --Check exclusion freshness and EnvironmentLayerDescriptor derivations",

		Transformation: AlembicTransformation::Enum::Project,

		Touched: &[
			"Element/Maintain/Configuration/Source/Format/Model/Run.rs",

			"Element/Maintain/Configuration/Source/Format/Exclusion/Project.rs",

			"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor.rs",

			".gitignore",

			"turbo.json",

			"Documentation/GitHub/EnvironmentVariables.md",
		],

		Source: "stale exclusion mirrors and hand-listed env files/keys",

		Target: "Format --Check refusal + EnvironmentLayerDescriptor projections",

		CanonicalRestatement: "Format::Exclusion::Project::Fn dry-run compares and fails on stale mirrors; .gitignore env entries and turbo.json globalDependencies/globalEnv gated/derived from EnvironmentLayerDescriptor::Source; EnvironmentVariables.md tables regenerated",

		Generalized: "Format --Check path + EnvironmentLayerDescriptor projections",

		ReuseLinks: &[
			(
				"Maintain::Format::Check",

				"Maintain::Format::Exclusion::Project",

				crate::RelationKind::Enum::DependsOn,

				"one projection",
			),

			(
				"Documentation::EnvironmentVariables",

				"Hosted::Environment::Vocabulary",

				crate::RelationKind::Enum::Generates,

				"generated tables",
			),
		],

		Witness: "freshness enforced by Format --Check/Template --Check/Codegen Profiles --Check; 0 hand drift",

		Travel: (4, 4),

		GeneticDistance: (0, 4),

		Consolidations: &[
			"one exclusion projection used by Format --Check, Template --Check, Codegen Profiles --Check",
		],

		Deletions: &["hand-listed env entries/keys", "stale exclusion mirrors"],

		Owner: "config-projections-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:TypeScript:ConsumerRows",

		Name: "Cocoon/Wind/Sky/Common Configuration first-party TS rows to Container rows",

		Transformation: AlembicTransformation::Enum::Translate,

		Touched: &[
			"Element/Cocoon/Source/FrameDiagnostic",

			"Element/Cocoon/Source/FrameQuarantineRecord",

			"Element/Cocoon/Source/FrameQuarantineSnapshot",

			"Element/Cocoon/Source/ValidatedExtHostFrame",

			"Element/Cocoon/Source/ReplyEnvelope",

			"Element/Cocoon/Source/SCMRelaySnapshot",

			"Element/Cocoon/Source/SchedulerSnapshot",

			"Element/Cocoon/Source/SCMHistoryMethodRow",

			"Element/Cocoon/Source/SurfaceDescriptorMeasurementRow",

			"Element/Cocoon/Source/MainContextShapeRow",

			"Element/Cocoon/Source/RewriteOutcome",

			"Element/Cocoon/Source/ExtHostRequestContext",

			"Element/Cocoon/Source/ReplyRoute",

			"Element/Cocoon/Source/ExtHostFrameHeader",

			"Element/Cocoon/Source/RunIdentity",

			"Element/Cocoon/Source/RunLogRecord",

			"Element/Wind/Source/WatchRegistration",

			"Element/Wind/Source/WatchFileChange",

			"Element/Wind/Source/ForwardFrame",

			"Element/Sky/Source/KeyedRetryQueueStats",

			"Element/Sky/Source/StructuredCoverageReport",

			"Element/Sky/Source/NotificationMessage",

			"Element/Sky/Source/NotificationAction",

			"Element/Sky/Source/NotifyResult",

			"Element/Common/TypeScript/Configuration/ServiceEntry",

			"Element/Common/TypeScript/Configuration/ServiceLayer",
		],

		Source: "first-party TS records and duplicate stats owners",

		Target: "canonical Container<Kind> rows with typed Body + Create* helper + deterministic NoticeID; measurement counters use ContainerCount + ToContainerCount",

		CanonicalRestatement: "every converted record is canonical Container<Kind> with typed Body + Create* helper and deterministic NoticeID; Sky ServiceGateStats deleted and Common ReadinessGateStats Container row reused (1 owner); SurfaceDescriptorRow consumers read canonical Row.NoticeID/Row.Body.*; upstream boundary DTOs (VS Code IFileChange, Rest/Tauri/Process mirrors, StructuredBridgeError wire outcome) preserved verbatim",

		Generalized: "Create* helpers + ContainerCount/ToContainerCount + canonical SurfaceDescriptorRow",

		ReuseLinks: &[
			(
				"TS:Cocoon/Wind/Sky/Common Configuration rows",

				"TS:Interface/Container.ts",

				crate::RelationKind::Enum::Implements,

				"canonical TS Container rows",
			),

			(
				"TS:Sky::KeyedRetryQueueStats",

				"TS:Common::ReadinessGateStats",

				crate::RelationKind::Enum::EquivalentTo,

				"one stats owner",
			),
		],

		Witness: "22 files converted/updated; 0 duplicate primitive owners introduced; 1 duplicate stats owner removed; task-304 addendum: Cocoon ExtHostRequestContext/ReplyRoute/ExtHostFrameHeader/RunIdentity/RunLogRecord + Wind ForwardFrame on Container<Kind>; ResolveReplyDisposition consumes Route.Body (single owner semantics); RunLog persists Record.Body boundary projection with zero wire drift; ReplyRoute fixtures unified through CreateReplyRoute; task-319 addendum: Sky NotificationAction/NotifyResult converted to Container<Kind> rows with Create helpers (reused across NotificationMessage Actions and NotifyWorkbench outcomes); remaining decision/option/outcome shapes classified as derived projections (MainThreadOwnershipDecision/Guard/EffectExpectation from SurfaceDescriptorRow), mechanism state/results with closures, option payloads, Error classes, or external wire DTO (StructuredBridgeError with nested Container coverage row); 0 duplicate owners added",

		Travel: (30, 30),

		GeneticDistance: (0, 1),

		Consolidations: &[
			"Sky ServiceGateStats deleted; Common ReadinessGateStats reused",

			"ReplyRoute test fixtures unified through CreateReplyRoute",

			"Sky NotificationAction/NotifyResult Create helpers reused across NotificationMessage Actions and NotifyWorkbench outcomes",
		],

		Deletions: &[
			"Sky ServiceGateStats duplicate owner",

			"duplicate ResolveReplyDisposition decision shape",

			"duplicate decision/option/outcome owners",
		],

		Owner: "ts-consumers-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:OntologyManifest:ElementsReconstruction",

		Name: "Ontology Migration Elements manifest/module reconstruction",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Substrate/Carrier/Source/Ontology/Migration/Manifest/Elements.rs",

			"Substrate/Carrier/Source/Ontology/Migration/Modules/Elements.rs",

			"Substrate/Carrier/Source/Ontology/Migration/Classification.rs",
		],

		Source: "corrupted Elements manifest/module shards (task-285)",

		Target: "reconstructed manifest/module rows via shared semantic classifier + shared classification groups",

		CanonicalRestatement: "reused 553 snapshot rows + shared semantic classifier + shared classification groups; 120 new Elements rows and 210 further declarations classified via existing Reviewed_Unchanged_*/Mapped_RenamePropagate_* groups (0 new groups); 62 module rows; Generated.rs rows excluded from Elements; duplicate IDs deduped",

		Generalized: "single semantic classifier + shared group registry + deterministic const/row ordering",

		ReuseLinks: &[
			(
				"Ontology::Migration::Elements::Manifest",

				"Ontology::Migration::Classification::GROUPS",

				crate::RelationKind::Enum::DependsOn,

				"shared groups",
			),

			(
				"Ontology::Migration::Elements::Manifest",

				"Ontology::Migration::Registry::MigrationRegistry",

				crate::RelationKind::Enum::Implements,

				"reconstructed rows",
			),
		],

		Witness: "manifest 7,854 rows / 272 groups / 0 errors; modules 6,740 / 0 errors; 0 new groups; duplicate IDs deduped",

		Travel: (7854, 7854),

		GeneticDistance: (0, 7854),

		Consolidations: &[
			"553 snapshot rows reused; 120 new Elements rows + 210 declarations classified into existing groups; 62 module rows",
		],

		Deletions: &["duplicate IDs", "Generated.rs rows from Elements"],

		Owner: "ontology-manifest-owner",

		FollowUps: &["task-278"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Codegen:FrameworkRouteVerbAndFamilies",

		Name: "Framework register, route projections, verb triples, generator lists and closed families consolidated",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Carrier::Ontology::Framework (32 FrameworkDescriptor rows)",

			"Element/Common/Configuration/Source/Domain/Route/**",

			"Element/Common/Configuration/Source/Domain/RouteShell/**",

			"Element/Wind route TS projections",

			"Element/Maintain/Configuration/Source/Registry/CodegenVerbs",

			"Element/Maintain/Configuration/Source/Generation/Discover",

			"Element/Maintain/Configuration/Source/Gate/Checks",

			"Element/Common/Configuration/Source/**",

			"Element/Hosted/Source/**",

			"Substrate/Reactor/Source/**",

			"Element/Mountain/Configuration/Source/**",
		],

		Source: "3 scattered framework registers, 4 hand Wind mirror TS files (~800 lines), 3 hand verb declarations, hand Codegen*/Derive* lists, 61 hand ALL/As_Str/From_Str/Default blocks",

		Target: "one FrameworkDescriptor table (32 rows) + Common Domain/Route tables + generated TS projections + one verb macro + GeneratorRegistry derivation helpers + Define_Closed_Module!/Define_Closed_Enum!",

		CanonicalRestatement: "3 framework registers folded into 1 FrameworkDescriptor table (32 rows, Link<R> relations) consumed by docs renderer + validator + codegen ledger; 4 hand Wind mirror TS files eliminated, single Common Overlays (17 rows)/Profiles (48)/RouteShell Table (10 rows with shape)/Routes tables feed 8 generated TS projections; Verb::Enum (27 variants)/Operations::Const (24 entries)/Codegen_Verbs (27 rows) emitted by one macro; hand generator source lists replaced by 3 GeneratorRegistry derivation helpers across 4 consumers; 61 hand closed-family blocks replaced by Carrier::Define_Closed_Module!/Define_Closed_Enum! (34 module + 27 inline families)",

		Generalized: "FrameworkDescriptor + Common::Domain::Route tables + verb macro + GeneratorRegistry derivation helpers + Define_Closed_Module!/Define_Closed_Enum!",

		ReuseLinks: &[
			(
				"Carrier::Ontology::Framework::FrameworkDescriptor",

				"Maintain::Documentation::FrameworkRegister",

				crate::RelationKind::Enum::Provides,

				"1 owner/3 consumers",
			),

			(
				"Common::Domain::Route",

				"Wind::RouteProjections",

				crate::RelationKind::Enum::Generates,

				"8 generated TS projections",
			),

			(
				"Carrier::ClosedFamilyModel::Define_Closed_Module",

				"Common/Hosted/Reactor/Mountain closed families",

				crate::RelationKind::Enum::Generates,

				"61 macro families",
			),
		],

		Witness: "1 owner/3 consumers framework; 4 hand mirrors eliminated; travel 1 owner -> 8 outputs; 0 drift pins; genetic distance 3 -> 1 verbs; 61 families macro-generated",

		Travel: (8, 8),

		GeneticDistance: (0, 61),

		Consolidations: &[
			"3 framework registers -> 1 FrameworkDescriptor table",

			"3 verb declarations -> 1 macro",

			"hand generator lists -> 3 GeneratorRegistry derivation helpers",

			"61 hand closed-family blocks -> macro families",
		],

		Deletions: &[
			"4 hand Wind mirror TS files (~800 lines)",

			"3 hand verb declarations",

			"61 hand ALL/As_Str/From_Str/Default blocks",
		],

		Owner: "codegen-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Measurement:ContainerAlgebraAndGateRows",

		Name: "Measurement rows unified on ContainerCount/ContainerMeasure and Gate rows",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Element/Maintain/Configuration/Source/Provenance/Check/Coverage.rs",

			"Element/Maintain/VerificationMatrix/Source/Coverage.rs",

			"Element/Maintain/Configuration/Source/Performance/Metrics/Impact_Selection.rs",

			"Element/Maintain/Configuration/Source/Performance/Metrics/Stage_Cache_Counts.rs",

			"Substrate/Hosted/Source/Execution/BestEffort/Metrics.rs",

			"Substrate/Reactor/Source/Operation/MetricsSnapshot.rs",

			"Substrate/Reactor/Source/Capability/Coverage.rs",

			"Substrate/Reactor/Source/Coverage/RouteCounts.rs",

			"Element/Mountain/Configuration/Source/ReactorProviders",

			"Element/Mountain/Configuration/Source/InstallProactor",

			"Element/Mountain/Configuration/Source/ReactorBestEffort",

			"Element/Maintain/Configuration/Source/Gate/Checks/GateCheck.rs",

			"Element/Maintain/Configuration/Source/Gate/Outcome/GateOutcome.rs",

			"Element/Maintain/Configuration/Source/Functionality/Registry",

			"Element/Maintain/Configuration/Source/Functionality/Claims.rs",

			"Element/Maintain/Test/Telemetry",

			"Element/Maintain/Test/Shard",

			"Element/Maintain/Test/Telemetry/Scan/Bundle.rs",
		],

		Source: "flagged ad-hoc raw-counter measurement rows and parallel counter rows",

		Target: "Carrier/Common::Notice ContainerCount/ContainerMeasure algebra + canonical GateCheck/GateOutcome Container rows + single-owner Functionality registry validator",

		CanonicalRestatement: "all flagged measurement rows use one ContainerCount/ContainerMeasure algebra (Provenance Check Coverage + Measure(); VerificationMatrix Coverage 17 ContainerCount fields + ContainerRatio Measure; Performance Metrics Impact_Selection + Stage_Cache_Counts; Hosted Execution BestEffort Metrics; Reactor Operation MetricsSnapshot/Capability Coverage/Coverage RouteCounts+CoverageReport; Mountain ReactorProviders/InstallProactor/ReactorBestEffort Metrics); GateCheck = Container<GateCheckKind> + GateOutcome validation hook; single-owner Functionality Registry validator over Functionality::{Catalog,Validate,Measure} + Claims::Validate_All with pure Validate_Claim_Rows/Unresolved_Anchor_Rows; Test Telemetry/Shard/Scan Bundle counters on ContainerCount; container-measurement scan extended to all Elements + Counts token",

		Generalized: "ContainerCount/ContainerMeasure algebra + GateCheck/GateOutcome rows + Functionality Registry validator",

		ReuseLinks: &[
			(
				"Measurement rows",

				"Carrier::MeasureModel::ContainerCount",

				crate::RelationKind::Enum::Implements,

				"one measurement algebra",
			),

			(
				"Maintain::Gate::Checks::GateCheck",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"canonical row",
			),
		],

		Witness: "measurement owner types reduced to one (Carrier); 0 parallel counter rows in scanned roots; all consumers use typed .Value()/typed comparisons",

		Travel: (17, 17),

		GeneticDistance: (0, 17),

		Consolidations: &[
			"one measurement algebra across Provenance/VerificationMatrix/Performance/Hosted/Reactor/Mountain/Test",

			"single-owner Functionality Registry validator",
		],

		Deletions: &["parallel raw-counter measurement rows in scanned roots"],

		Owner: "measurement-gates-followup-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Reactor:CommandRuntimeUnification",

		Name: "IPC ReactorCommands and ReactorDomainCommands unified into CommandRuntime",

		Transformation: AlembicTransformation::Enum::Deduplicate,

		Touched: &[
			"Element/Mountain/Configuration/Source/IPC/ReactorCommands/**",

			"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/**",

			"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands.rs",

			"Element/Mountain/Configuration/Source/IPC/CommandRuntime.rs",

			"Element/Mountain/Configuration/Source/IPC/CommandRuntime/**",

			"Element/Mountain/Configuration/Source/IPC/ReactorConformance",

			"Element/Mountain/Configuration/Source/IPC/ReactorParity",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",

			"Element/Mountain/Configuration/Source/IPC/IPC.rs",
		],

		Source: "duplicated IPC/ReactorCommands and IPC/ReactorDomainCommands slices (109 files: 61 source + 48 test)",

		Target: "canonical IPC::CommandRuntime (82 files: 35 source + 47 test)",

		CanonicalRestatement: "one CommandRuntime with 7 slice-generic entry points (Decode::Fn::<S>, Dispatch::Try/TryWithPlan/TryWithContext::<S>, Plan::Available/Requirements/Current::<S>) reused by both File and Domain slices; 1 Slice::Trait + 2 markers (File/Domain), 1 Command::Trait + 2 impls, 1 ExecutionContext, 1 Proactor, 1 Handle; closed Slice::Enum selector; Command::File::Enum (12) + Command::Domain::Enum (158) in one Command owner; CommandRuntime root file fixed to sibling Source/IPC/CommandRuntime.rs",

		Generalized: "Slice-generic CommandRuntime entry points + closed Slice::Enum selector + one Command owner",

		ReuseLinks: &[
			(
				"IPC::ReactorCommands + ReactorDomainCommands",

				"IPC::CommandRuntime",

				crate::RelationKind::Enum::MapsTo,

				"one runtime owner",
			),

			(
				"IPC::CommandRuntime::Decode/Dispatch/Plan",

				"Slice::Trait",

				crate::RelationKind::Enum::DependsOn,

				"slice-generic entry points",
			),
		],

		Witness: "109 old files -> 82 files; duplicates collapsed (ExecutionContext 2->1, Proactor stack 8->4, Handle 2->1, Capacity 2->1, Dispatch 6->3, Plan 6->3, Decode arg stack 8->4, Decode::Fn 2->1, Runtime::Dispatch 2->1, Runtime::Execute 2->1, test Support 2->1, ProactorOrdersCompletions 2->1, Test roots 2->1); verified after task-313/task-335: generated CommandWire.rs has 12 file + 158 domain rows/arms matching CommandRuntime Command::File/Domain enums exactly; CommandRuntime root file fixed to sibling Source/IPC/CommandRuntime.rs; follow-up lineage task-313/task-314/task-335 completed",

		Travel: (7, 7),

		GeneticDistance: (0, 13),

		Consolidations: &[
			"109 old files -> 82 files; ExecutionContext/Proactor/Handle/Capacity/Dispatch/Plan/Decode stacks unified",

			"one Slice::Trait + 2 markers, one Command::Trait + 2 impls",

			"CommandRuntime root file fixed to sibling Source/IPC/CommandRuntime.rs; generated CommandWire.rs 12 file + 158 domain rows/arms match CommandRuntime enums",
		],

		Deletions: &[
			"109 deleted files (58 ReactorCommands/** + 50 ReactorDomainCommands/** + 1 ReactorDomainCommands.rs)",

			"duplicate Proactor stack, Handle, Capacity, Dispatch, Plan, Decode implementations",
		],

		Owner: "reactor-runtime-followup-owner",

		FollowUps: &["task-313", "task-314", "task-335"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Elements:AirGroveRemainingRows",

		Name: "Air ApplicationState and Grove Binary build-contract rows to Container rows",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Air/Source/ApplicationState/RequestStatus",

			"Element/Air/Source/ApplicationState/ResourceUsage",

			"Element/Air/Source/ApplicationState/PerformanceMetrics",

			"Element/Air/Source/ApplicationState/ConnectionInfo",

			"Element/Air/Source/ApplicationState/ConnectionHealthReport",

			"Element/Air/Source/ApplicationState/Struct",

			"Element/Grove/Source/Binary/Build/RuntimeBuild",

			"Element/Grove/Source/Binary/Build/ServiceRegister/Contract",

			"Element/Grove/Source/Binary/Main/Entry/Contract/BuildResult",

			"Element/Grove/Source/Binary/Main/Contract/ExtensionInfo",

			"Element/Grove/Source/Binary/Main/Contract/ValidationResult",
		],

		Source: "Air ApplicationState internal rows and Grove Binary build-contract rows",

		Target: "Common::Notice::Define_Notice_Kind Container rows (AirRequestStatus, GroveBuildResult etc.) with NoticeID/Validate contracts; external serde wire shapes preserved verbatim",

		CanonicalRestatement: "Air RequestStatus -> RequestStatusKind/RequestStatusRow (NoticeID RequestID, Columns RequestID/Service/StartedAt/Status/Progress); ResourceUsage/PerformanceMetrics/ConnectionInfo/ConnectionHealthReport/ApplicationState snapshot converted or classified boundary; Grove BuildResult -> BuildResultKind/BuildResultRow (NoticeID output path), ExtensionInfo/ValidationResult/RuntimeBuild/HeartbeatHandle/ServiceRegistration/ServiceRegistrationResult converted; consumers use .Body + Validate/NoticeID",

		Generalized: "Define_Notice_Kind Container rows + Validate/NoticeID contracts + boundary payload classification",

		ReuseLinks: &[
			(
				"Air::ApplicationState rows",

				"Common::Notice::Define_Notice_Kind",

				crate::RelationKind::Enum::Implements,

				"Container rows",
			),

			(
				"Grove::Binary build-contract rows",

				"Common::Notice::Define_Notice_Kind",

				crate::RelationKind::Enum::Implements,

				"Container rows",
			),
		],

		Witness: "consumers/tests use .Body + Validate/NoticeID; serde wire shapes unchanged; no stale field access",

		Travel: (5, 5),

		GeneticDistance: (0, 5),

		Consolidations: &[
			"Air ApplicationState + Grove Binary build-contract rows on canonical Container rows",
		],

		Deletions: &["local row structs"],

		Owner: "all-elements-owner",

		FollowUps: &["task-298", "task-299", "task-301"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Carrier:VerbTableMacroAndFrameworkRows",

		Name: "Define_Closed_Verb_Table! macro and FrameworkDescriptor rows",

		Transformation: AlembicTransformation::Enum::Generate,

		Touched: &[
			"Substrate/Carrier/Source/ClosedFamilyModel.rs",

			"Substrate/Carrier/Source/Ontology/Framework.rs",

			"Element/Maintain/Configuration/Source/Registry/CodegenVerbs",

			"Element/Maintain/Configuration/Source/Registry/Operations",

			"Element/Maintain/Configuration/Source/Registry/Verb",
		],

		Source: "triple-maintained Verb::Enum (27) + Operations::Const (24) + Registry::Codegen_Verbs (27) tables and scattered framework rows",

		Target: "Define_Closed_Verb_Table! macro + FrameworkDescriptor rows",

		CanonicalRestatement: "one macro declaration emits the closed enum via Define_Closed_Module!/Define_Closed_Enum! plus the operations table and registry rows from the same declaration; FrameworkDescriptor gains FrameworkRegisterProjection, FrameworkDescriptorRegister, AlembicReuse (Proposed), ClosedFamilyMacroMigration, LawViolationReporting rows + task-46/79/85 rows; labels/defaults preserved; family methods stay in impl blocks",

		Generalized: "Define_Closed_Verb_Table! reusable pattern + FrameworkDescriptor rows",

		ReuseLinks: &[
			(
				"Define_Closed_Verb_Table!",

				"Carrier::ClosedFamilyModel::Define_Closed_Module",

				crate::RelationKind::Enum::DependsOn,

				"one declaration emits all",
			),

			(
				"Maintain verb/operations/registry triple",

				"Define_Closed_Verb_Table!",

				crate::RelationKind::Enum::Implements,

				"one source",
			),
		],

		Witness: "one source for verb enum + operations + registry rows; 0 hand triple tables; FrameworkDescriptor rows registered (AlembicReuse Proposed); task-318 composed Maintain Define_Codegen_Verb_Table! with Carrier Define_Closed_Verb_Table! (Maintain layers clap ValueEnum + Run pointers/Operations::Const over one declaration)",

		Travel: (3, 3),

		GeneticDistance: (0, 3),

		Consolidations: &[
			"one declaration for enum+operations+registry rows",

			"FrameworkDescriptor rows added",

			"Maintain Define_Codegen_Verb_Table! composed with Carrier Define_Closed_Verb_Table!",
		],

		Deletions: &[
			"triple-maintained Verb::Enum/Operations::Const/Codegen_Verbs tables",
		],

		Owner: "framework-invention-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Console:CarrierContextAndRows",

		Name: "ConsoleViewer Carrier dependency, telemetry Container rows and Docker context",

		Transformation: AlembicTransformation::Enum::Reuse,

		Touched: &[
			"TelemetryStack/ConsoleViewer/Cargo.toml",

			"TelemetryStack/ConsoleViewer/Source/Main.rs",

			"TelemetryStack/ConsoleViewer.Dockerfile",

			"TelemetryStack/ConsoleViewer/Cargo.lock",
		],

		Source: "ConsoleViewer standalone without Carrier and wire-body-only telemetry rows",

		Target: "Carrier dependency + SpanRecordRow/LogRecordRow/TelemetrySessionRow Container rows over OTLP wire bodies + Docker context copying Carrier",

		CanonicalRestatement: "TelemetryStack/ConsoleViewer declares Carrier = ../../Substrate/Carrier (workspace.dependencies + dependencies); Main.rs exposes SpanRecordRow/LogRecordRow/TelemetrySessionRow Container rows over OTLP wire bodies; Dockerfiles copy Substrate/Carrier/Cargo.toml + Source",

		Generalized: "Carrier Container rows + Docker context Carrier copy",

		ReuseLinks: &[(
			"ConsoleViewer telemetry rows",

			"Carrier::ContainerSchema::Container",

			crate::RelationKind::Enum::Implements,

			"Container rows over OTLP wire bodies",
		)],

		Witness: "Carrier dependency wired; 3 Container rows over OTLP wire bodies; Docker context includes Carrier manifest+Source; Cargo.lock regeneration deferred to authorized verification",

		Travel: (3, 3),

		GeneticDistance: (0, 3),

		Consolidations: &[
			"ConsoleViewer telemetry rows on Carrier Container rows",
		],

		Deletions: &["wire-body-only row shapes"],

		Owner: "all-elements-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Tests:ClosedFamilyAndRouteParity",

		Name: "Closed-family ALL slices, MessagePriority macro and canonical route projection parity",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Substrate/Hosted/Source/Toolchain/Test",

			"Substrate/Hosted/Source/Policy/Test",

			"Substrate/Reactor/Source/BestEffort/Test",

			"Element/Common/Configuration/Source/Workbench/MessagePriority.rs",

			"Element/Wind/Test/Route/**",
		],

		Source: "local family tables, hand-written MessagePriority enum+Default, legacy hand-mirror route subsets",

		Target: "macro-owned ALL slices, Carrier::Define_Closed_Module! MessagePriority, canonical route projection parity (Profiles 48 == ProfileRoutes 48 keys, Overlays 17, ShellVariants 10) + canonical profile mappings",

		CanonicalRestatement: "closed-family test loops consume macro-owned ALL slices via .iter().copied() (Hosted Toolchain/Policy, Reactor BestEffort); MessagePriority migrated from hand-written enum+Default to Carrier::Define_Closed_Module! (one owner for ALL/As_Str/From_Str/Default/serde/Ord); Wind route tests assert canonical projection parity (Profiles 48 == ProfileRoutes 48 keys, Overlays 17, ShellVariants 10) instead of legacy hand-mirror subsets; canonical profile mappings grove/server-node/sky/vine-grpc/oxc-bundle/swc-bundle/bundled added",

		Generalized: "Define_Closed_Module!/Define_Closed_Enum! ALL slices + canonical route projection parity assertions",

		ReuseLinks: &[
			(
				"Hosted/Reactor closed-family tests",

				"Carrier::ClosedFamilyModel::Define_Closed_Module",

				crate::RelationKind::Enum::DependsOn,

				"macro-owned ALL slices",
			),

			(
				"Wind route tests",

				"Common::Domain::Route::{Profiles,Overlays,Routes}/RouteShell::Table",

				crate::RelationKind::Enum::DependsOn,

				"canonical parity",
			),
		],

		Witness: "0 local family tables; MessagePriority single owner; Profiles 48 == ProfileRoutes 48 keys, Overlays 17, ShellVariants 10; canonical profile mappings added",

		Travel: (4, 4),

		GeneticDistance: (0, 4),

		Consolidations: &[
			"macro-owned ALL slices",

			"canonical profile mappings grove/server-node/sky/vine-grpc/oxc-bundle/swc-bundle/bundled",
		],

		Deletions: &[
			"local family tables",

			"hand-written MessagePriority enum+Default",

			"legacy hand-mirror route subsets",
		],

		Owner: "tests-behavior-owner",

		FollowUps: &[],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:CommandWireGeneratorPaths",

		Name: "CommandWire generator paths propagated to IPC::CommandRuntime",

		Transformation: AlembicTransformation::Enum::Normalize,

		Touched: &[
			"Element/Maintain/Configuration/Source/CommandWire/Facts.rs",

			"Element/Maintain/Configuration/Source/CommandWire/Render.rs",

			"Element/Maintain/Configuration/Source/CommandWire/Compute.rs",

			"Element/Maintain/Configuration/Source/CommandWire/Render/Header.template",

			"Element/Maintain/Configuration/Source/CommandWire.rs",

			"Element/Maintain/GeneratorRegistry/Source/Library.rs",

			"Element/Maintain/Test/CommandWire.rs",

			"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",

			"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",
		],

		Source: "old ReactorCommands/ReactorDomainCommands Command.rs paths in CommandWire generator inputs/renderer/tests/generated projection",

		Target: "CommandRuntime/Command/{File,Domain}.rs paths in generator inputs/renderer/tests + regenerated generated projection",

		CanonicalRestatement: "Facts Inputs[2]/[4] -> CommandRuntime/Command/{File,Domain}.rs; Render Table_Spec::Impl_Path -> crate::IPC::CommandRuntime::Command::{File,Domain}::Enum; Compute Parse_Variants labels, Header.template, CommandWire docs, GeneratorRegistry Maintain.CommandWire Inputs rows and Test/CommandWire expected impl lines updated; generated CommandWire.rs has exactly two wire() impl blocks targeting CommandRuntime slice enums, FILE_ROWS/DOMAIN_ROWS unchanged, zero old path references; CommandWire.certificate.json regeneration deferred to task-161",

		Generalized: "CommandWire generator path constants + typed projection",

		ReuseLinks: &[
			(
				"Maintain::CommandWire::Facts",

				"Mountain::IPC::CommandRuntime::Command::File",

				crate::RelationKind::Enum::DependsOn,

				"input path",
			),

			(
				"Maintain::CommandWire::Render",

				"Mountain::IPC::CommandRuntime::Command::Domain",

				crate::RelationKind::Enum::Generates,

				"wire impl paths",
			),
		],

		Witness: "Inputs/Render/Compute/Header/docs/GeneratorRegistry/Test all name CommandRuntime paths; generated .rs has two wire() impl blocks targeting CommandRuntime enums; 0 old-path references; certificate regeneration deferred to task-161",

		Travel: (6, 6),

		GeneticDistance: (0, 6),

		Consolidations: &[
			"one CommandRuntime path owner propagated to CommandWire generator inputs/renderer/tests/generated projection",
		],

		Deletions: &[
			"IPC::ReactorCommands/ReactorDomainCommands path references in generated .rs",
		],

		Owner: "maintain-followup-owner",

		FollowUps: &["task-161"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:ModelRowsLanded",

		Name: "Maintain model row bodies converted to canonical Container bodies under Kind subjects",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Element/Maintain/** (293 files: Derive*/CodegenDTO extraction models, ToolsCore/Codegen* leaf crates, ConfigurationCore, VerificationMatrix, Configuration/Source/{Tools,Template,Registry})",

			"Element/Maintain/{Scenario,Dependency,ServiceGraph,Oracle,Runtime,Repository,Manual,Format,Icon,Query,Implementation,Facts,FeatureCore,Knowledge,KnowledgeCore,PerformanceCore,PerformanceDocumentation,TemplateCore,Intake,Manifest,Serve,Release,Transfer,DocumentationCore}/Source/**",

			"65 Maintain Cargo.toml Carrier dependencies",
		],

		Source: "~391 plain row/model structs across Maintain and stateful mechanism/parser types",

		Target: "Carrier::Row<Kind> Container bodies with Define_Container_Kind!/Define_Notice_Kind! (Columns + Validate identity-field hook) + As_Container projection (1 Container = 1 C); mechanism/value atoms explicitly classified",

		CanonicalRestatement: "293 files in Element/Maintain + 65 Cargo.toml Carrier deps; ~391 plain row/model structs re-modeled as Carrier::Row<Kind> Container bodies with Define_Container_Kind!/Define_Notice_Kind! (Columns + Validate identity-field hook) + As_Container projection (1 Container = 1 C); stateful mechanism/parser types (fixture guards, owned children, CDP/REPL clients, redb/git2 handles, salsa input, lifetime-bound extractors) explicitly classified as mechanism/value atoms instead of forced rows; 450 total Kind macros in touched files, 1 canonical pattern; Ledger.rs gained Owner_Rows/Generator_Rows/Artifact_Rows/Finding_Rows Container projections; 3 adapter tests added as Validate negative controls; 14 mechanism blocks stripped after Clone audit; Clone audit 0 missing",

		Generalized: "one Container row pattern across 60+ Maintain crates and 4 Elements adapters (Validate/Columns/Row/As_Container shape, 0 per-domain row wrappers) + Container_Rows projections",

		ReuseLinks: &[
			(
				"Maintain model rows",

				"Carrier::ContainerSchema::Container",

				crate::RelationKind::Enum::Implements,

				"one canonical row pattern",
			),

			(
				"Maintain::Registry::Ledger",

				"Container_Rows projections",

				crate::RelationKind::Enum::Provides,

				"Owner/Generator/Artifact/Finding_Rows",
			),
		],

		Witness: "293 files + 65 Cargo.toml; ~391 row/model structs on Carrier::Row<Kind>; 450 Kind macros; 1 canonical pattern; 3 adapter negative-control tests; 14 mechanism blocks stripped; Clone audit 0 missing; consumers/adapters/projection regeneration in follow-ups 336-340",

		Travel: (64, 64),

		GeneticDistance: (0, 450),

		Consolidations: &[
			"~391 plain row/model structs unified on one Container row pattern",

			"Ledger.rs Owner_Rows/Generator_Rows/Artifact_Rows/Finding_Rows Container projections instead of parallel row views",

			"14 mechanism blocks stripped after Clone audit",

			"3 adapter tests added as Validate negative controls",
		],

		Deletions: &[
			"superseded plain-struct treatment replaced in place (no canonical owners deleted)",
		],

		Owner: "maintain-models-followup-owner",

		FollowUps: &[
			"task-336", "task-337", "task-338", "task-339", "task-340",
		],

		State: crate::NoticeStatus::Enum::Owned,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Maintain:FunctionalityAdapters",

		Name: "Generator/validator/gate/verb and VerificationMatrix metadata inverted into Functionality descriptors with behaviour adapters",

		Transformation: AlembicTransformation::Enum::Consolidate,

		Touched: &[
			"Element/Maintain/GeneratorRegistry/Source/Library.rs",

			"Element/Maintain/Configuration/Source/Registry.rs",

			"Element/Maintain/VerificationMatrix/Source/Registry.rs",

			"Element/Maintain/Configuration/Source/Registry/Projection.rs",

			"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",

			"Element/Maintain/Configuration/Source/Gate/Checks.rs",

			"Element/Maintain/VerificationMatrix/Source/Model.rs",
		],

		Source: "authored generator/derivation/validator/gate/verb/verification metadata duplicated with Functionality/Ontology descriptors",

		Target: "single Functionality/Ontology descriptor source + behaviour adapters (ID/Verb/Inputs/Run fn pointers/anchors)",

		CanonicalRestatement: "Generator rows keep behaviour adapters (ID, Verb, Owner link) and Derivation rows keep adapters (ID, Version, Verb, Section, Artifact_Order, behaviour link); Producer/Source/Version/Schema/Certificate/Regen/Policy/Status/Model/Inputs/Outputs/Renderer/Effect/Gate metadata moves into Functionality/Ontology descriptors; Registry Validators 56/Derivation_Gates 17/Codegen_Verbs 26 keep Name+Inputs+Run adapters and derive Description/family/plane/primitive/generation/state/evidence; VerificationMatrix Rows 91 keep ID+anchors and derive Statement/Kind/Source from descriptors; Gate_Inputs remains single input owner",

		Generalized: "Functionality/Ontology descriptor source + behaviour-adapter join in Functionality::Catalog/Claims",

		ReuseLinks: &[
			(
				"Maintain::GeneratorRegistry::Generators/Derivations",

				"Maintain::Functionality::Catalog",

				crate::RelationKind::Enum::DependsOn,

				"descriptor source",
			),

			(
				"Maintain::VerificationMatrix::Registry::Rows",

				"Maintain::Functionality::Claims",

				crate::RelationKind::Enum::DependsOn,

				"claim descriptors",
			),
		],

		Witness: "Audit complete: Generators 37, Validators 56, Derivation_Gates 17, Codegen_Verbs 26, Verification Rows 91, Gaps 0; behaviour adapters to remain; descriptor inversion in progress",

		Travel: (6, 6),

		GeneticDistance: (0, 6),

		Consolidations: &[
			"one descriptor source for generator/validator/gate/verb/verification metadata with behaviour adapters",
		],

		Deletions: &["superseded authored metadata copies (pending inversion)"],

		Owner: "all-maintain-owner",

		FollowUps: &["task-244", "task-245", "task-246"],

		State: crate::NoticeStatus::Enum::Owned,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Codegen:RouteProjectionGroundwork",

		Name: "Route projection groundwork: typed Overlay rows, shell shape dimensions and generated Wind route mirrors",

		Transformation: AlembicTransformation::Enum::Project,

		Touched: &[
			"Element/Common/Configuration/Source/Domain/Route/**",

			"Element/Common/Configuration/Source/Domain/RouteShell/**",

			"Element/Maintain/CodegenRoute/**",

			"Element/Maintain/GeneratorRegistry/Source/Library.rs",

			"Element/Wind/RouteCatalog",

			"Element/Wind/RoutePresets",

			"Element/Vine",

			"Element/Mountain",
		],

		Source: "hand Wind route mirrors and flat route tables",

		Target: "Common::Domain::Route::Overlays typed Overlay rows (17), RouteShell::Table::Shell shape dimensions, Common renderers Route::Project::{Profiles,ProfileRoutes,Overlays} + RouteShell::Project::ShellVariants, CodegenRoute 8 projections",

		CanonicalRestatement: "Overlays typed Overlay rows (17 incl. Production.* + Flavor/ProductFlavor/Tiers); RouteShell::Table::Shell shape dimensions; Common renderers Route::Project::{Profiles,ProfileRoutes,Overlays} + RouteShell::Project::ShellVariants; CodegenRoute 8 projections; GeneratorRegistry Maintain.Codegen.Route Outputs updated; Wind hand mirrors Profiles/ProfileRoutes/Overlays/ShellVariants replaced with generated projections; consumers Vine/Maintain/Mountain tests updated; remaining: route TS renderers emit canonical Container<RouteRowKind> rows (NoticeID + Body + typed slots) and checked-in Cocoon/Wind/Sky files regenerated",

		Generalized: "Route::Project renderers + RouteShell::Project::ShellVariants + CodegenRoute 8 projections",

		ReuseLinks: &[
			(
				"Common::Domain::Route::Overlays",

				"Wind::RouteCatalog",

				crate::RelationKind::Enum::Generates,

				"generated projection",
			),

			(
				"Common::Domain::RouteShell::Table",

				"Wind::RoutePresets",

				crate::RelationKind::Enum::Generates,

				"generated projection",
			),
		],

		Witness: "Overlays 17 typed rows; RouteShell shell shape dimensions; 8 CodegenRoute projections; Wind hand mirrors replaced; consumers updated; Container<RouteRowKind> renderer conversion and checked-in regeneration remaining",

		Travel: (8, 8),

		GeneticDistance: (0, 8),

		Consolidations: &[
			"Wind Profiles/ProfileRoutes/Overlays/ShellVariants hand mirrors replaced with generated projections",
		],

		Deletions: &["Wind route hand mirrors"],

		Owner: "codegen-followup-owner",

		FollowUps: &["task-272"],

		State: crate::NoticeStatus::Enum::Owned,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Store:DerivedAlembicProjections",

		Name: "Alembic Register persistence, projections and validator gate",

		Transformation: AlembicTransformation::Enum::ReModel,

		Touched: &[
			"Substrate/Store/Source/Derived/Alembic.rs",

			"Substrate/Store/Source/Derived/Kind.rs",

			"Substrate/Store/Source/Derived/Schema/All.rs",

			"Substrate/Store/Source/Derived/Codec.rs",

			"Substrate/Tabular/Source/Storage/Table/Derived/AlembicFlow.rs",

			"Substrate/Tabular/Source/Storage/Table/Derived/AlembicBenchmarkReport.rs",

			"Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",

			"Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs",

			"Element/Maintain/Configuration/Source/Gate/Checks.rs",

			"Element/Maintain/Configuration/Source/Registry.rs",

			"Element/Maintain/GeneratorRegistry/Source/Library.rs",

			"Documentation/GitHub/AlembicRegister.md",

			"Element/Common/TypeScript/Interface/Alembic.ts",

			"Element/Common/TypeScript/Function/Alembic.ts",
		],

		Source: "Alembic Register rows only in Carrier::AlembicModel memory",

		Target: "Store::Derived kinds AlembicFlow/AlembicBenchmarkReport (tags 22/23) + CodegenFramework::AlembicRegister doc/TS renderers + Validate alembic-register + Gate AlembicRegisterCheck + Maintain.Codegen.Alembic generator/verb",

		CanonicalRestatement: "one Seed_Rows procedural feed -> derived rows + generated doc + generated TS mirror + one pure Validate_Register shared by generator/validator/gate",

		Generalized: "Derived row projection round-trip + renderer freshness gate",

		ReuseLinks: &[
			(
				"Store::Derived::Alembic",

				"Carrier::AlembicModel::Seed_Register",

				crate::RelationKind::Enum::Implements,

				"one register owner",
			),

			(
				"Maintain::Validate::Alembic_Register",

				"CodegenFramework::AlembicRegister::Validate_Register",

				crate::RelationKind::Enum::DependsOn,

				"one pure law check",
			),

			(
				"CodegenFramework::AlembicRegister",

				"Store::Derived::Publish",

				crate::RelationKind::Enum::Generates,

				"same rows published",
			),
		],

		Witness: "derived reads equal Seed_Register; doc/TS equal renders; negative controls reject violated law/out-of-range ratio",

		Travel: (48, 48),

		GeneticDistance: (0, 48),

		Consolidations: &["one law check shared by generator/validator/gate"],

		Deletions: &["hand-maintained alembic table in projections"],

		Owner: "alembic-persistence-owner",

		FollowUps: &["task-341"],

		State: crate::NoticeStatus::Enum::Implemented,
	},

	AlembicSeedRow {

		FlowID: "Alembic:Rename:GenericInnerCanonicalization",

		Name: "Module-derived canonical names for generic inner declarations (Rust + TS)",

		Transformation: AlembicTransformation::Enum::Rename,

		Touched: &[
			"Element/** (12,200+ first-party Rust files)",

			"Element/** (74 TS files)",

			"Substrate/Carrier/Source/Ontology/Migration/Manifest/** (2,488 Rust + 74 TS rows)",

			"Substrate/Syntactic/Source/Rename/**",

			"Element/Common/TypeScript/Function/Rename/**",

			"Element/Common/TypeScript/Generated/** (ProviderType generator/generated surface)",
		],

		Source: "generic inner names Struct/Enum/Type/Trait colliding across modules",

		Target: "module-derived canonical Container/Carrier/Ontology type names via one Migration::Rename PropagationMap schema driving Rust syn and TS OXC passes",

		CanonicalRestatement: "module-scoped rename of Struct/Enum/Type/Trait across 12,200+ first-party Rust files + 74 TS files (47,800+ identifier edits; 2,488 Rust + 74 TS manifest rows); one canonical Migration::Rename PropagationMap schema drives both Rust syn and TS OXC passes (Syntactic::Rename); cfg-alternative duplicate declarations unified onto one base canonical per module; DTO projections derive from canonical Mapped/Family strings (no hand tables); ProviderType generator/generated surface updated once at generator + projection",

		Generalized: "one Migration::Rename PropagationMap schema for Rust syn + TS OXC passes + module-derived canonical naming (2,400+ distinct canonicals)",

		ReuseLinks: &[
			(
				"Ontology::Migration::Rename::PropagationMap",

				"Substrate::Syntactic::Rename",

				crate::RelationKind::Enum::DependsOn,

				"Rust syn pass",
			),

			(
				"Ontology::Migration::Rename::PropagationMap",

				"TS:Function/Rename (OXC)",

				crate::RelationKind::Enum::DependsOn,

				"TS OXC pass",
			),

			(
				"Migration::Rename canonical names",

				"DTO projections",

				crate::RelationKind::Enum::Generates,

				"derived from Mapped/Family strings",
			),
		],

		Witness: "12,200+ Rust files + 74 TS files; 47,800+ identifier edits; 2,488 Rust + 74 TS manifest rows; 2,400+ distinct module-derived canonicals; ContainerMeasure coverage of live rows 2484/2519 (~98.6%); residual explicit old declarations 0; 35 macro-generated closed-module rows pending ontology reclassification (task-343); reporting tasks 223-228/262 completed",

		Travel: (2484, 2519),

		GeneticDistance: (35, 2519),

		Consolidations: &[
			"cfg-alternative duplicate declarations unified onto one base canonical per module",

			"one PropagationMap schema drives Rust syn and TS OXC passes",

			"DTO projections derive from canonical Mapped/Family strings",
		],

		Deletions: &[
			"generic inner names Struct/Enum/Type/Trait replaced by unique module-derived semantic names",
		],

		Owner: "generic-name-followup-owner",

		FollowUps: &["task-343"],

		State: crate::NoticeStatus::Enum::Owned,
	},
];

use bbtree::unsync::BBTreeMap;
