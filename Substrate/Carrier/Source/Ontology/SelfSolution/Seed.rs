//! # Carrier::Ontology::SelfSolution::Seed: canonical self-description, realizations and register
//!
//! ## Contract
//!
//! - Canonical_Type_Descriptors describes the self-solution concepts as
//!   canonical Ontology TypeDescriptor rows (System, SystemDescriptor,
//!   Realization, Projection, Solve, Realize, VerifyFixedPoint, FixedPoint,
//!   Equivalence, Parity, Conformance, Certificate, Evidence, SolutionScope,
//!   SelfSolutionRegister, Coverage, Fulfillment) with typed roles,
//!   capabilities and TypeRelation links; Canonical_Descriptor_Relations
//!   attaches the typed relation rows.
//! - Canonical_Scope builds the stratified exactness scope Scope:Land with
//!   every required Container row; Canonical_Realizations builds the six
//!   realization planes (Land Rust, Land TypeScript, VS Code in Rust, VS Code
//!   in Node, Build System, Product Plane); Canonical_Projections builds the
//!   typed projection descriptors over the existing Projection owner;
//!   Canonical_Equivalences builds the typed equivalence rows.
//! - Canonical_Register assembles one validated SelfSolutionRegister:
//!   descriptor, realizations, projections, solve, realize, fixed point
//!   verification, fixed point, certificate, evidence, equivalences, parities,
//!   conformances, scope and the explicit deferred verification Placeholder. It
//!   is the one procedural feed of the self-solution; no hand-maintained table
//!   exists outside these canonical rows.
//! - The canonical register is descriptor-complete and verification-pending:
//!   required Containers are Implemented (covered 100%) but not yet Verified
//!   (fulfilled 0%), the fixed point is Equivalent but not Stable because one
//!   explicit Deferred verification Placeholder remains, and Check_Exactness
//!   therefore reports Exact = false until verification is authorized.
//!
//! ## Limits
//!
//! - Pure seed construction only; persistence lives in Store::Derived and
//!   generation in Maintain.

/// Builds one canonical Ontology TypeDescriptor row with roles, capabilities
/// and alias.
fn Descriptor(
	TypeID: &str,

	Name: &str,

	Category: TypeCategory::Enum,

	Family: TypeFamily::Enum,

	MetaType: MetaType::Enum,

	Roles: &[TypeRole::Enum],

	Capabilities: &[Capability::Enum],
) -> TypeDescriptor {
	let mut Row = TypeDescriptor::New(
		TypeID.to_string(),
		Name.to_string(),
		Family,
		Category,
		MetaType,
	);

	for Role in Roles {
		Row = Row.With_Role(*Role);
	}

	for Value in Capabilities {
		Row = Row.With_Capability(*Value);
	}

	Row.With_Alias(TypeID.to_string())
}

/// Attaches typed relation rows to their source TypeDescriptor rows.
fn Attach_Relations(
	Descriptors: Vec<TypeDescriptor>,

	Relations: Vec<TypeRelationRow::Struct>,
) -> Vec<TypeDescriptor> {
	let mut Out = Descriptors;

	for Relation in Relations {
		for Row in Out.iter_mut() {
			if Row.Body.TypeID == Relation.Source {
				*Row = Row.clone().With_Relation(Relation.clone());
				break;
			}
		}
	}

	Out
}

/// Canonical typed relations among the self-solution TypeDescriptor rows.
pub fn Canonical_Descriptor_Relations() -> Vec<TypeRelationRow::Struct> {
	let R = |Source: &str,

	         Target: &str,

	         Relation: TypeRelation::Enum,

	         Label: &str| {
		TypeRelationRow::Struct::New(
			Source.to_string(),
			Target.to_string(),
			Relation,
			Label.to_string(),
		)
	};

	vec![
		R(
			"Type:System",
			"Type:SystemDescriptor",
			TypeRelation::Enum::Contains,
			"describes",
		),
		R(
			"Type:System",
			"Type:SelfSolutionRegister",
			TypeRelation::Enum::Contains,
			"registers",
		),
		R(
			"Type:System",
			"Type:SolutionScope",
			TypeRelation::Enum::Contains,
			"scopes",
		),
		R(
			"Type:SystemDescriptor",
			"Type:Realization",
			TypeRelation::Enum::Generates,
			"declares",
		),
		R(
			"Type:SystemDescriptor",
			"Type:Projection",
			TypeRelation::Enum::Generates,
			"projects",
		),
		R(
			"Type:SystemDescriptor",
			"Type:Solve",
			TypeRelation::Enum::Generates,
			"solves",
		),
		R(
			"Type:Solve",
			"Type:SystemDescriptor",
			TypeRelation::Enum::Resolves,
			"solves",
		),
		R(
			"Type:Realize",
			"Type:Projection",
			TypeRelation::Enum::Implements,
			"realizes",
		),
		R(
			"Type:Projection",
			"Type:Realization",
			TypeRelation::Enum::MapsTo,
			"projects",
		),
		R(
			"Type:Realization",
			"Type:System",
			TypeRelation::Enum::Implements,
			"realizes",
		),
		R(
			"Type:FixedPoint",
			"Type:SystemDescriptor",
			TypeRelation::Enum::EquivalentTo,
			"fixed point",
		),
		R(
			"Type:VerifyFixedPoint",
			"Type:FixedPoint",
			TypeRelation::Enum::Verifies,
			"verifies",
		),
		R(
			"Type:Certificate",
			"Type:FixedPoint",
			TypeRelation::Enum::Verifies,
			"certifies",
		),
		R(
			"Type:Certificate",
			"Type:Parity",
			TypeRelation::Enum::Verifies,
			"certifies",
		),
		R(
			"Type:Certificate",
			"Type:Conformance",
			TypeRelation::Enum::Verifies,
			"certifies",
		),
		R(
			"Type:Evidence",
			"Type:Certificate",
			TypeRelation::Enum::References,
			"supports",
		),
		R(
			"Type:Equivalence",
			"Type:Realization",
			TypeRelation::Enum::References,
			"relates",
		),
		R(
			"Type:Parity",
			"Type:Realization",
			TypeRelation::Enum::Checks,
			"checks",
		),
		R(
			"Type:Conformance",
			"Type:Realization",
			TypeRelation::Enum::Checks,
			"checks",
		),
		R(
			"Type:Coverage",
			"Type:SolutionScope",
			TypeRelation::Enum::Measures,
			"measures",
		),
		R(
			"Type:Fulfillment",
			"Type:SolutionScope",
			TypeRelation::Enum::Measures,
			"measures",
		),
	]
}

/// Canonical TypeDescriptor rows of every self-solution concept, with relations
/// attached.
#[allow(bindings_with_variant_name)]
pub fn Canonical_Type_Descriptors() -> Vec<TypeDescriptor> {
	let Structure = TypeFamily::Enum::Structure;

	let Information = TypeFamily::Enum::Information;

	let Relation = TypeFamily::Enum::Relation;

	let Process = TypeFamily::Enum::Process;

	let Base: Vec<TypeDescriptor> = vec![
		Descriptor(
			"Type:System",
			"System",
			TypeCategory::Enum::System,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Container, TypeRole::Enum::Origin],
			&[Capability::Enum::Contain, Capability::Enum::Generate],
		),
		Descriptor(
			"Type:SystemDescriptor",
			"SystemDescriptor",
			TypeCategory::Enum::SystemDescriptor,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Container, TypeRole::Enum::Communicator],
			&[Capability::Enum::Contain, Capability::Enum::Reference],
		),
		Descriptor(
			"Type:Realization",
			"Realization",
			TypeCategory::Enum::Realization,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Manifestation, TypeRole::Enum::Container],
			&[Capability::Enum::Transform, Capability::Enum::Generate],
		),
		Descriptor(
			"Type:Projection",
			"Projection",
			TypeCategory::Enum::Projection,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Manifestation, TypeRole::Enum::Origin],
			&[Capability::Enum::Generate, Capability::Enum::Transform],
		),
		Descriptor(
			"Type:Solve",
			"Solve",
			TypeCategory::Enum::Process,
			Process,
			MetaType::Enum::Process,
			&[TypeRole::Enum::Container, TypeRole::Enum::Origin],
			&[Capability::Enum::Transform, Capability::Enum::Generate],
		),
		Descriptor(
			"Type:Realize",
			"Realize",
			TypeCategory::Enum::Process,
			Process,
			MetaType::Enum::Process,
			&[TypeRole::Enum::Container, TypeRole::Enum::Origin],
			&[Capability::Enum::Transform, Capability::Enum::Generate],
		),
		Descriptor(
			"Type:VerifyFixedPoint",
			"VerifyFixedPoint",
			TypeCategory::Enum::Process,
			Process,
			MetaType::Enum::Process,
			&[TypeRole::Enum::Observer, TypeRole::Enum::Container],
			&[Capability::Enum::Observe, Capability::Enum::Reference],
		),
		Descriptor(
			"Type:FixedPoint",
			"FixedPoint",
			TypeCategory::Enum::FixedPoint,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Container, TypeRole::Enum::Manifestation],
			&[Capability::Enum::Contain, Capability::Enum::Generate],
		),
		Descriptor(
			"Type:Equivalence",
			"Equivalence",
			TypeCategory::Enum::Equivalence,
			Relation,
			MetaType::Enum::Relation,
			&[TypeRole::Enum::Subject, TypeRole::Enum::Contained],
			&[Capability::Enum::Reference],
		),
		Descriptor(
			"Type:Parity",
			"Parity",
			TypeCategory::Enum::Parity,
			Relation,
			MetaType::Enum::Relation,
			&[TypeRole::Enum::Subject, TypeRole::Enum::Observer],
			&[Capability::Enum::Reference, Capability::Enum::Observe],
		),
		Descriptor(
			"Type:Conformance",
			"Conformance",
			TypeCategory::Enum::Conformance,
			Relation,
			MetaType::Enum::Relation,
			&[TypeRole::Enum::Subject, TypeRole::Enum::Observer],
			&[Capability::Enum::Reference, Capability::Enum::Observe],
		),
		Descriptor(
			"Type:Certificate",
			"Certificate",
			TypeCategory::Enum::Certificate,
			Information,
			MetaType::Enum::Information,
			&[TypeRole::Enum::Communicator, TypeRole::Enum::Contained],
			&[
				Capability::Enum::Notify,
				Capability::Enum::Announce,
				Capability::Enum::Reference,
			],
		),
		Descriptor(
			"Type:Evidence",
			"Evidence",
			TypeCategory::Enum::Evidence,
			Information,
			MetaType::Enum::Information,
			&[TypeRole::Enum::Contained, TypeRole::Enum::Subject],
			&[Capability::Enum::Reference, Capability::Enum::Observe],
		),
		Descriptor(
			"Type:SolutionScope",
			"SolutionScope",
			TypeCategory::Enum::Scope,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Container, TypeRole::Enum::Subject],
			&[Capability::Enum::Contain, Capability::Enum::Organize],
		),
		Descriptor(
			"Type:SelfSolutionRegister",
			"SelfSolutionRegister",
			TypeCategory::Enum::Registry,
			Structure,
			MetaType::Enum::Structure,
			&[TypeRole::Enum::Container, TypeRole::Enum::Origin],
			&[
				Capability::Enum::Contain,
				Capability::Enum::Store,
				Capability::Enum::Organize,
			],
		),
		Descriptor(
			"Type:Coverage",
			"Coverage",
			TypeCategory::Enum::Report,
			Information,
			MetaType::Enum::Information,
			&[TypeRole::Enum::Communicator, TypeRole::Enum::Observer],
			&[
				Capability::Enum::Reference,
				Capability::Enum::Notify,
				Capability::Enum::Observe,
			],
		),
		Descriptor(
			"Type:Fulfillment",
			"Fulfillment",
			TypeCategory::Enum::Report,
			Information,
			MetaType::Enum::Information,
			&[TypeRole::Enum::Communicator, TypeRole::Enum::Observer],
			&[
				Capability::Enum::Reference,
				Capability::Enum::Notify,
				Capability::Enum::Observe,
			],
		),
	];

	Attach_Relations(Base, Canonical_Descriptor_Relations())
}

/// Canonical type identities of every self-solution concept.
pub fn Canonical_Type_IDs() -> Vec<String> {
	Canonical_Type_Descriptors()
		.iter()
		.map(|Each| Each.Body.TypeID.clone())
		.collect()
}

/// Canonical stratified exactness scope Scope:Land with every required
/// Container row.
pub fn Canonical_Scope() -> Scope {
	let mut Out = Scope::New("Scope:Land", "Land");

	for Row in Canonical_Type_Descriptors() {
		Out = Out.With_Required(RequiredContainer::Struct::New(
			&Row.Body.TypeID,
			&Row.Body.Name,
			"TypeDescriptor",
			"Substrate/Carrier",
			"LandRust",
			crate::NoticeStatus::Enum::Implemented,
			true,
		));
	}

	for Plane in [
		RealizationPlane::Enum::LandRust,
		RealizationPlane::Enum::LandTypeScript,
		RealizationPlane::Enum::VSCodeRust,
		RealizationPlane::Enum::VSCodeNode,
		RealizationPlane::Enum::BuildSystem,
		RealizationPlane::Enum::ProductPlane,
	] {
		for Row in super::Description::Plane_Requirements(Plane) {
			Out = Out.With_Required(Row);
		}
	}

	for Row in super::RootConfig::Requirements() {
		Out = Out.With_Required(Row);
	}

	Out
}

/// Builds one realization row with canonical notices and projection identities.
fn Build_Realization(
	RealizationID: &str,

	Name: &str,

	Plane: RealizationPlane::Enum,

	Language: RealizationLanguage::Enum,

	Owner: &str,

	Root: &str,

	Status: crate::NoticeStatus::Enum,

	Canonical: &[&str],

	Projection_Targets: &[&str],
) -> Realization {
	let mut Row = Realization::New(
		RealizationID,
		Name,
		Plane,
		Language,
		Owner,
		Root,
		"SystemDescriptor:Land",
		Status,
	);

	for Canonical_ID in Canonical {
		Row = Row.With_Canonical(*Canonical_ID);
	}

	for Target in Projection_Targets {
		Row = Row.With_Projection(&format!("Projection:{Target}"));
	}

	Row
}

/// Canonical realization rows: Land Rust, Land TypeScript, VS Code in Rust, VS
/// Code in Node, Build System, Product Plane.
pub fn Canonical_Realizations() -> Vec<Realization> {
	let Land_Canonical: &[&str] = &[
		"Type:System",
		"Type:SystemDescriptor",
		"Type:Realization",
		"Type:Projection",
		"Type:Solve",
		"Type:Realize",
		"Type:VerifyFixedPoint",
		"Type:FixedPoint",
		"Type:Equivalence",
		"Type:Parity",
		"Type:Conformance",
		"Type:Certificate",
		"Type:Evidence",
		"Type:SolutionScope",
		"Type:SelfSolutionRegister",
		"Type:Coverage",
		"Type:Fulfillment",
	];

	let TypeScript_Canonical: &[&str] = &[
		"Type:System",
		"Type:SystemDescriptor",
		"Type:Realization",
		"Type:Projection",
		"Type:Solve",
		"Type:Realize",
		"Type:VerifyFixedPoint",
		"Type:FixedPoint",
		"Type:Equivalence",
		"Type:Parity",
		"Type:Conformance",
		"Type:Certificate",
		"Type:Evidence",
		"Type:SolutionScope",
		"Type:SelfSolutionRegister",
		"Type:Coverage",
		"Type:Fulfillment",
	];

	let VSCode_Canonical: &[&str] = &[
		"Type:System",
		"Type:SystemDescriptor",
		"Type:Realization",
		"Type:Projection",
		"Type:FixedPoint",
		"Type:Equivalence",
		"Type:Parity",
		"Type:Conformance",
		"Type:Certificate",
		"Type:Evidence",
	];

	let Build_Canonical: &[&str] = &[
		"Type:System",
		"Type:SystemDescriptor",
		"Type:Projection",
		"Type:Solve",
		"Type:Realize",
		"Type:VerifyFixedPoint",
		"Type:FixedPoint",
		"Type:Certificate",
		"Type:Evidence",
		"Type:Conformance",
	];

	let Product_Canonical: &[&str] = &[
		"Type:System",
		"Type:Realization",
		"Type:Projection",
		"Type:Conformance",
		"Type:Evidence",
	];

	vec![
		Build_Realization(
			"Realization:LandRust",
			"Land Rust",
			RealizationPlane::Enum::LandRust,
			RealizationLanguage::Enum::Rust,
			"Substrate/Carrier + Element/Maintain",
			"Substrate/Carrier",
			crate::NoticeStatus::Enum::Implemented,
			Land_Canonical,
			&[
				"Substrate/Carrier/Source/Ontology/SelfSolution.rs",
				"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",
			],
		),
		Build_Realization(
			"Realization:LandTypeScript",
			"Land TypeScript",
			RealizationPlane::Enum::LandTypeScript,
			RealizationLanguage::Enum::TypeScript,
			"Element/Common/TypeScript",
			"Element/Common/TypeScript",
			crate::NoticeStatus::Enum::Owned,
			TypeScript_Canonical,
			&[
				"Element/Common/TypeScript/Interface/Ontology.ts",
				"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",
				"Element/Common/TypeScript/Function/Ontology.ts",
			],
		),
		Build_Realization(
			"Realization:VSCodeRust",
			"VS Code in Rust",
			RealizationPlane::Enum::VSCodeRust,
			RealizationLanguage::Enum::Rust,
			"Element/Rest + Element/Mountain + Substrate",
			"Element",
			crate::NoticeStatus::Enum::Owned,
			VSCode_Canonical,
			&["Element/Rest/Configuration/Source"],
		),
		Build_Realization(
			"Realization:VSCodeNode",
			"VS Code in Node",
			RealizationPlane::Enum::VSCodeNode,
			RealizationLanguage::Enum::Node,
			"Element/Mountain + Element/Rest",
			"Element/Mountain",
			crate::NoticeStatus::Enum::Owned,
			VSCode_Canonical,
			&["Element/Mountain/Configuration/Source"],
		),
		Build_Realization(
			"Realization:BuildSystem",
			"Build System",
			RealizationPlane::Enum::BuildSystem,
			RealizationLanguage::Enum::Mixed,
			"Element/Maintain/Configuration/Source/Build",
			"Element/Maintain/Configuration/Source/Build",
			crate::NoticeStatus::Enum::Owned,
			Build_Canonical,
			&["Element/Maintain/Configuration/Source/Build"],
		),
		Build_Realization(
			"Realization:ProductPlane",
			"Product Plane",
			RealizationPlane::Enum::ProductPlane,
			RealizationLanguage::Enum::Mixed,
			"Element/Mountain/Configuration/Source/ApplicationState",
			"Element/Mountain/Configuration/Source/ApplicationState",
			crate::NoticeStatus::Enum::Declared,
			Product_Canonical,
			&["Element/Mountain/Configuration/Source/ApplicationState"],
		),
	]
}

/// Builds one projection descriptor over the canonical Projection owner.
fn Build_Projection(
	Kind: crate::ProjectionKind::Enum,

	Target: &str,

	Generator: &str,

	Realization: &str,
) -> crate::Projection {
	let Digest = Digest_Of_Projection(
		Kind,
		"SystemDescriptor:Land",
		Target,
		Generator,
		Realization,
	);

	New_Projection(
		Kind,
		"SystemDescriptor:Land",
		Target,
		Generator,
		Realization,
		&Digest,
	)
}

/// Canonical projection descriptors of the self-solution realizations.
pub fn Canonical_Projections() -> Vec<crate::Projection> {
	let mut Out = vec![
		Build_Projection(
			crate::ProjectionKind::Enum::Rust,
			"Substrate/Carrier/Source/Ontology/SelfSolution.rs",
			"Carrier::Ontology::SelfSolution",
			"Realization:LandRust",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::Gate,
			"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",
			"Maintain::Validate::Check::Self_Solution",
			"Realization:LandRust",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::TypeScript,
			"Element/Common/TypeScript/Interface/Ontology.ts",
			"Common::TypeScript::Interface::Ontology",
			"Realization:LandTypeScript",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::TypeScript,
			"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",
			"Common::TypeScript::Interface::Ontology::SelfSolution",
			"Realization:LandTypeScript",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::TypeScript,
			"Element/Common/TypeScript/Function/Ontology.ts",
			"Common::TypeScript::Function::Ontology",
			"Realization:LandTypeScript",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::Rust,
			"Element/Rest/Configuration/Source",
			"Rest::Configuration::Source",
			"Realization:VSCodeRust",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::Node,
			"Element/Mountain/Configuration/Source",
			"Mountain::Configuration::Source",
			"Realization:VSCodeNode",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::BuildArtifact,
			"Element/Maintain/Configuration/Source/Build",
			"Maintain::Configuration::Source::Build",
			"Realization:BuildSystem",
		),
		Build_Projection(
			crate::ProjectionKind::Enum::Dispatch,
			"Element/Mountain/Configuration/Source/ApplicationState",
			"Mountain::Configuration::Source::ApplicationState",
			"Realization:ProductPlane",
		),
	];

	Out.extend(super::RootConfig::Projections());

	Out
}

/// Canonical equivalence rows over the shared canonical notices.
pub fn Canonical_Equivalences() -> Vec<Equivalence> {
	vec![
		Equivalence::New(
			"Equivalence:VSCode",
			"Realization:VSCodeRust",
			"Realization:VSCodeNode",
			crate::RelationKind::Enum::EquivalentTo,
			true,
			"VS Code in Rust and VS Code in Node both realize the shared canonical notices of SystemDescriptor:Land",
			"Scope:Land",
		),
		Equivalence::New(
			"Equivalence:Land",
			"Realization:LandRust",
			"Realization:LandTypeScript",
			crate::RelationKind::Enum::MapsTo,
			true,
			"Land Rust and Land TypeScript both project the shared canonical notices of SystemDescriptor:Land",
			"Scope:Land",
		),
	]
}

/// Builds the one canonical self-solution register (descriptor-complete,
/// verification-pending).
pub fn Canonical_Register() -> SelfSolutionRegister {
	let mut Register = SelfSolutionRegister::New();

	let Scope = Canonical_Scope();

	Register.Register_Scope(Scope.clone());

	let Registry = TypeRegistry::From_Descriptors(Canonical_Type_Descriptors());

	let mut Descriptor = SystemDescriptor::New(
		"SystemDescriptor:Land",
		"Land",
		"Scope:Land",
		Registry,
	);

	let mut Realizations = Canonical_Realizations();

	let mut Projections = Canonical_Projections();

	for Row in Realizations.iter_mut() {
		for Plane_Projection in
			super::Description::Plane_Projections(Row.Body.Plane)
		{
			*Row = Row.clone().With_Projection(Plane_Projection.Id());
			Projections.push(Plane_Projection);
		}
	}

	for Row in &Realizations {
		Descriptor = Descriptor.With_Realization(&Row.Body.RealizationID);
	}

	for Row in &Projections {
		Descriptor = Descriptor.With_Projection(Row.Id());
	}

	Register.Register_Descriptor(Descriptor.clone());

	for Row in &Realizations {
		Register.Register_Realization(Row.clone());
	}

	for Row in &Projections {
		Register.Register_Projection(Row.clone());
	}

	Register.Register_Solve(Solve::New(&Descriptor));

	for Row in &Projections {
		Register.Register_Realize(Realize::From_Projection(
			Row,
			&Row.Body.Realization,
		));
	}

	let Verification_Gap = Placeholder::From_Body(
		String::from("Placeholder:Scope:Land:Verification"),
		PlaceholderFields::Struct {
			Slot: String::from("Verification"),
			Expected: String::from(
				"Maintain Validate self-solution and Gate SelfSolutionCheck",
			),
			ExpectedContainer: String::from("System:Land"),
			State: PlaceholderState::Enum::Deferred,
			Required: false,
			Provenance: String::from(
				"static-only phase; verification commands deferred",
			),
			..PlaceholderFields::Struct::default()
		},
	);

	Register.Register_Residual_Gap(Verification_Gap.clone());

	for Gap in super::RootConfig::Gaps() {
		Register.Register_Residual_Gap(Gap);
	}

	let Residual_Count = Register.Unresolved_Residual_Gap_Count();

	let (Verify, FixedPoint, Fixed_Certificate) = Verify_Fixed_Point(
		"System:Land",
		&Descriptor,
		&Realizations,
		&Projections,
		Residual_Count,
	);

	Register.Register_VerifyFixedPoint(Verify);

	Register.Register_FixedPoint(FixedPoint.clone());

	Register.Register_Certificate(Fixed_Certificate.clone());

	Register.Register_Evidence(Evidence::New(
		EvidenceFamily::Enum::Digest,
		&FixedPoint.Body.FixedPointID,
		"Substrate/Carrier/Source/Ontology/SelfSolution/Operation.rs",
		&Digest_Text(&format!(
			"{}|{}",
			FixedPoint.Body.DescriptorDigest, FixedPoint.Body.RealizedDigest
		)),
		ContainerWeight::New(1),
		FixedPoint.Body.Equivalent,
	));

	for Row in Canonical_Equivalences() {
		let mut Equivalence_Row = Row;

		let Certificate = Certificate::New(
			CertificateFamily::Enum::Equivalence,
			&Equivalence_Row.Body.EquivalenceID,
			"Scope:Land",
			&Digest_Text(&Equivalence_Row.Body.Witness),
			Equivalence_Row.Body.Holds,
			"Carrier::Ontology::SelfSolution",
			vec![Evidence_ID(
				EvidenceFamily::Enum::Relation,
				&Equivalence_Row.Body.EquivalenceID,
			)],
			"equivalence witness over canonical realization identities",
		);

		Equivalence_Row.Body.CertificateID = Certificate.Id().to_string();

		Register.Register_Certificate(Certificate);

		Register.Register_Evidence(Evidence::New(
			EvidenceFamily::Enum::Relation,
			&Equivalence_Row.Body.EquivalenceID,
			"Substrate/Carrier/Source/Ontology/SelfSolution/EquivalenceRow.rs",
			&Digest_Text(&Equivalence_Row.Body.Witness),
			ContainerWeight::New(1),
			Equivalence_Row.Body.Holds,
		));

		Register.Register_Equivalence(Equivalence_Row);
	}

	let Left = Realizations
		.iter()
		.find(|Each| Each.Body.RealizationID == "Realization:VSCodeRust")
		.cloned();

	let Right = Realizations
		.iter()
		.find(|Each| Each.Body.RealizationID == "Realization:VSCodeNode")
		.cloned();

	if let (Some(Left_Row), Some(Right_Row)) = (Left, Right) {
		let Parity_ID = "Parity:VSCodeRust:VSCodeNode";

		let Obligations = Derive_Obligations(
			&Left_Row,
			&Right_Row,
			crate::RelationKind::Enum::EquivalentTo,
		);

		let mut Parity_Row = Parity::New(
			Parity_ID,
			"Realization:VSCodeRust",
			"Realization:VSCodeNode",
			"Scope:Land",
			Obligations,
		);

		let Certificate = Certificate::New(
			CertificateFamily::Enum::Parity,
			Parity_ID,
			"Scope:Land",
			&Digest_Text(&format!(
				"{}|{}|{}",
				Parity_ID,
				Parity_Row.Body.Passed.Value(),
				Parity_Row.Body.Total.Value()
			)),
			Parity_Row.Body.Holds,
			"Carrier::Ontology::SelfSolution",
			vec![Evidence_ID(EvidenceFamily::Enum::Relation, Parity_ID)],
			"parity obligations derived from Realization.Canonical rows",
		);

		Parity_Row.Body.CertificateID = Certificate.Id().to_string();

		Register.Register_Certificate(Certificate);

		Register.Register_Evidence(Evidence::New(
			EvidenceFamily::Enum::Relation,
			Parity_ID,
			"Substrate/Carrier/Source/Ontology/SelfSolution/ParityRow.rs",
			&Digest_Text(&format!(
				"{}|{}",
				Parity_Row.Body.Passed.Value(),
				Parity_Row.Body.Total.Value()
			)),
			ContainerWeight::New(1),
			Parity_Row.Body.Holds,
		));

		Register.Register_Parity(Parity_Row);
	}

	for Row in &Realizations {
		let mut Conformance_Row =
			Build_Conformance(&Descriptor, Row, &Projections, &Scope);

		let Certificate = Certificate::New(
			CertificateFamily::Enum::Conformance,
			&Conformance_Row.Body.ConformanceID,
			"Scope:Land",
			&Digest_Text(&format!(
				"{}|{}|{}",
				Conformance_Row.Body.ConformanceID,
				Conformance_Row.Body.Passed.Value(),
				Conformance_Row.Body.Total.Value()
			)),
			Conformance_Row.Body.Holds,
			"Carrier::Ontology::SelfSolution",
			vec![Evidence_ID(
				EvidenceFamily::Enum::Realization,
				&Row.Body.RealizationID,
			)],
			"conformance checks against the canonical SystemDescriptor",
		);

		Conformance_Row.Body.CertificateID = Certificate.Id().to_string();

		Register.Register_Certificate(Certificate);

		Register.Register_Evidence(Evidence::New(
			EvidenceFamily::Enum::Realization,
			&Row.Body.RealizationID,
			&Row.Body.Root,
			&Row.Body.Digest,
			ContainerWeight::New(1),
			Conformance_Row.Body.Holds,
		));

		Register.Register_Conformance(Conformance_Row);
	}

	let mut System_Row = System::New(
		"System:Land",
		"Land",
		"SystemDescriptor:Land",
		"Scope:Land",
	);

	for Row in &Realizations {
		System_Row = System_Row.With_Realization(&Row.Body.RealizationID);
	}

	for Row in &Projections {
		System_Row = System_Row.With_Projection(Row.Id());
	}

	System_Row = System_Row.With_FixedPoint(&FixedPoint.Body.FixedPointID);

	for Row in Register.Body.Certificates.values() {
		System_Row = System_Row.With_Certificate(Row.Id());
	}

	for Row in &Register.Body.ResidualGaps {
		System_Row = System_Row.With_Residual_Gap(Row.Id());
	}

	Register.Register_System(System_Row);

	Register.Body.SystemID = String::from("System:Land");

	Register.Body.DescriptorID = String::from("SystemDescriptor:Land");

	Register.Body.ScopeID = String::from("Scope:Land");

	Register
}

use crate::{
	ContainerWeight,
	Placeholder,
	PlaceholderFields,
	PlaceholderState,
};
use super::{
	super::{
		Capabilities::Capability,
		Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
		Descriptor::TypeDescriptor,
		Registry::TypeRegistry,
		Relations::{TypeRelation, TypeRelationRow},
	},
	CertificateRow::{Certificate, CertificateFamily},
	ConformanceRow::Build_Conformance,
	Descriptor::SystemDescriptor,
	Digest::Digest_Text,
	EquivalenceRow::Equivalence,
	EvidenceRow::{Evidence, Evidence_ID, EvidenceFamily},
	Operation::{Realize, Solve, Verify_Fixed_Point},
	ParityRow::{Derive_Obligations, Parity},
	Projection::{Digest_Of_Projection, New_Projection},
	RealizationRow::{Realization, RealizationLanguage, RealizationPlane},
	Register::SelfSolutionRegister,
	Root::System,
	Scope::{RequiredContainer, Scope},
};
