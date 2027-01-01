//! # Carrier::Ontology::KindSeed: Substrate Kind marker registrations in the one TypeRegistry
//!
//! ## Contract
//!
//! - `Kind_Markers() -> Vec<KindMarkerRow::Struct>` is the ONE typed register
//!   of every Substrate Kind marker (module-qualified `TypeID`, marker `Name`,
//!   owning `Module` and canonical `Aliases`); duplicate marker names in
//!   different modules stay distinct by module-qualified TypeID.
//! - `Kind_Descriptors() -> Vec<TypeDescriptor>` derives one classified
//!   descriptor per marker: Structure family / Schema category / Structure
//!   meta-type, Container+Subject roles, Contain/Store/Organize/Reference
//!   capabilities, parent `Schema`, typed `Body`/ `Status`/`Measure` slots and
//!   typed `IsA`/`Contains` relation rows.
//! - `Builtin_Descriptors()` appends these rows so the builtin registry, graph
//!   and Store projections all share the one seed;
//!   `Validate_Kind_Completeness()` refuses a marker whose classification,
//!   profile, slots, relations, module or source is incomplete.
//!
//! ## Limits
//!
//! - Registration and classification validation only; Maintain gates consume
//!   this register and the migration manifest owns historical renames.

/// One Substrate Kind marker registration row.
pub mod KindMarkerRow {
	/// One marker registration row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Module-qualified canonical TypeID.
		pub TypeID: String,

		/// Canonical Kind marker name.
		pub Name: String,

		/// Owning source module path.
		pub Module: String,

		/// Canonical aliases of the marker (for example `Pulse::EntryKind`).
		pub Aliases: Vec<String>,
	}
}

/// The one typed register of every Substrate Kind marker.
pub fn Kind_Markers() -> Vec<KindMarkerRow::Struct> {
	vec![
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::ChannelSubject"),

			Name: String::from("ChannelSubject"),

			Module: String::from("Substrate/Carrier/Source/ContainerSchema.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::FacetKind"),

			Name: String::from("FacetKind"),

			Module: String::from("Substrate/Carrier/Source/ContainerSchema.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::ContainerKind"),

			Name: String::from("ContainerKind"),

			Module: String::from("Substrate/Carrier/Source/CarrierModel.rs"),

			Aliases: vec![String::from("NestKind")],
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::UniverseSubject"),

			Name: String::from("UniverseSubject"),

			Module: String::from("Substrate/Carrier/Source/CarrierModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::LawSubject"),

			Name: String::from("LawSubject"),

			Module: String::from("Substrate/Carrier/Source/LawModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::ConnectorSubject"),

			Name: String::from("ConnectorSubject"),

			Module: String::from("Substrate/Carrier/Source/ConnectorModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::ProjectionSubject"),

			Name: String::from("ProjectionSubject"),

			Module: String::from("Substrate/Carrier/Source/ConnectorModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::FunctionalityKind"),

			Name: String::from("FunctionalityKind"),

			Module: String::from(
				"Substrate/Carrier/Source/FunctionalityModel.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::FunctionalityRegistryKind"),

			Name: String::from("FunctionalityRegistryKind"),

			Module: String::from(
				"Substrate/Carrier/Source/FunctionalityModel.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::TypeDescriptorKind"),

			Name: String::from("TypeDescriptorKind"),

			Module: String::from(
				"Substrate/Carrier/Source/Ontology/Descriptor.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::TypeRegistryKind"),

			Name: String::from("TypeRegistryKind"),

			Module: String::from(
				"Substrate/Carrier/Source/Ontology/Registry.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::TypeGraphKind"),

			Name: String::from("TypeGraphKind"),

			Module: String::from(
				"Substrate/Carrier/Source/Ontology/Registry.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::UniversalTypeKind"),

			Name: String::from("UniversalTypeKind"),

			Module: String::from(
				"Substrate/Carrier/Source/Ontology/UniversalType.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::FrameworkDescriptorKind"),

			Name: String::from("FrameworkDescriptorKind"),

			Module: String::from(
				"Substrate/Carrier/Source/Ontology/Framework.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::AlembicFlowSubject"),

			Name: String::from("AlembicFlowSubject"),

			Module: String::from("Substrate/Carrier/Source/AlembicModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::AlembicRegisterKind"),

			Name: String::from("AlembicRegisterKind"),

			Module: String::from("Substrate/Carrier/Source/AlembicModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Carrier::AlembicBenchmarkReportKind"),

			Name: String::from("AlembicBenchmarkReportKind"),

			Module: String::from("Substrate/Carrier/Source/AlembicModel.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Evidential::RecordKind"),

			Name: String::from("RecordKind"),

			Module: String::from("Substrate/Evidential/Source/Record/Row.rs"),

			Aliases: vec![
				String::from("Pulse::EntryKind"),
				String::from("Pulse::Record::Entry::EntryKind"),
			],
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Operational::Context::Type::ContextKind"),

			Name: String::from("ContextKind"),

			Module: String::from(
				"Substrate/Operational/Source/Context/Type.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Operational::Activation::Activation::ActivationKind",
			),

			Name: String::from("ActivationKind"),

			Module: String::from(
				"Substrate/Operational/Source/Activation/Activation.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Operational::Activation::Invocation::InvocationKind",
			),

			Name: String::from("InvocationKind"),

			Module: String::from(
				"Substrate/Operational/Source/Activation/Invocation.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Operational::Activation::Receipt::ReceiptKind",
			),

			Name: String::from("ReceiptKind"),

			Module: String::from(
				"Substrate/Operational/Source/Activation/Receipt.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Operational::Activation::Cue::CueKind"),

			Name: String::from("CueKind"),

			Module: String::from(
				"Substrate/Operational/Source/Activation/Cue.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Operational::Activation::Guard::GuardKind"),

			Name: String::from("GuardKind"),

			Module: String::from(
				"Substrate/Operational/Source/Activation/Guard.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Vocabulary::Node::NodeKind",
			),

			Name: String::from("NodeKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Vocabulary/Node.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Structure::Connection::ConnectionKind",
			),

			Name: String::from("ConnectionKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Structure/Connection.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Structure::Cell::CellKind",
			),

			Name: String::from("CellKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Structure/Cell.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Structure::Port::PortKind",
			),

			Name: String::from("PortKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Structure/Port.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Structure::Attribute::AttributeKind",
			),

			Name: String::from("AttributeKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Structure/Attribute.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Compositional::Graph::Structure::Connective::ConnectiveKind",
			),

			Name: String::from("ConnectiveKind"),

			Module: String::from(
				"Substrate/Compositional/Source/Graph/Structure/Connective.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Constructive::Requirement::Declaration::Spec::RequirementKind",
			),

			Name: String::from("RequirementKind"),

			Module: String::from(
				"Substrate/Constructive/Source/Requirement/Declaration/Spec.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Projective::ProjectionKind"),

			Name: String::from("ProjectionKind"),

			Module: String::from("Substrate/Projective/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Projective::Render::Plan::ProjectionPlanKind",
			),

			Name: String::from("ProjectionPlanKind"),

			Module: String::from("Substrate/Projective/Source/Render/Plan.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Projective::Render::Column::ProjectionColumnKind",
			),

			Name: String::from("ProjectionColumnKind"),

			Module: String::from(
				"Substrate/Projective/Source/Render/Column.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Projective::Render::Cell::RenderCellKind"),

			Name: String::from("RenderCellKind"),

			Module: String::from("Substrate/Projective/Source/Render/Cell.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Pulse::Span::SpanKind"),

			Name: String::from("SpanKind"),

			Module: String::from("Substrate/Pulse/Source/Span.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Pulse::Record::Watch::WatchKind"),

			Name: String::from("WatchKind"),

			Module: String::from("Substrate/Pulse/Source/Record/Watch.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Pulse::Capture::Ring::CaptureRingKind"),

			Name: String::from("CaptureRingKind"),

			Module: String::from("Substrate/Pulse/Source/Capture/Ring.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Reactive::ScheduleKind"),

			Name: String::from("ScheduleKind"),

			Module: String::from("Substrate/Reactive/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Spatial::CellKind"),

			Name: String::from("CellKind"),

			Module: String::from("Substrate/Spatial/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Composite::Material::Material::MaterialKind"),

			Name: String::from("MaterialKind"),

			Module: String::from(
				"Substrate/Composite/Source/Material/Material.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Composite::Foundation::Coordinate::Coordinate::CoordinateKind",
			),

			Name: String::from("CoordinateKind"),

			Module: String::from(
				"Substrate/Composite/Source/Foundation/Coordinate/Coordinate.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Composite::Structure::Proposal::Proposal::ProposalKind",
			),

			Name: String::from("ProposalKind"),

			Module: String::from(
				"Substrate/Composite/Source/Structure/Proposal/Proposal.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Composite::Structure::Atlas::Node::AtlasNodeKind",
			),

			Name: String::from("AtlasNodeKind"),

			Module: String::from(
				"Substrate/Composite/Source/Structure/Atlas/Node.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Syntactic::Summary::Type::SummaryKind"),

			Name: String::from("SummaryKind"),

			Module: String::from("Substrate/Syntactic/Source/Summary/Type.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Syntactic::Summary::Item::SummaryItemKind"),

			Name: String::from("SummaryItemKind"),

			Module: String::from("Substrate/Syntactic/Source/Summary/Item.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Source::SourceKind",
			),

			Name: String::from("SourceKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Source.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Module::ModuleKind",
			),

			Name: String::from("ModuleKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Module.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Declaration::DeclarationKind",
			),

			Name: String::from("DeclarationKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Declaration.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Type_Decl::TypeDeclKind",
			),

			Name: String::from("TypeDeclKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Type_Decl.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Type_Member::TypeMemberKind",
			),

			Name: String::from("TypeMemberKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Type_Member.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Patch::PatchKind",
			),

			Name: String::from("PatchKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Patch.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Import::ImportKind",
			),

			Name: String::from("ImportKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Import.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Model::Declare::Import_Decl::ImportDeclKind",
			),

			Name: String::from("ImportDeclKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Model/Declare/Import_Decl.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Parse::Diagnostic::DiagnosticKind",
			),

			Name: String::from("DiagnosticKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Parse/Diagnostic.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Validate::Diagnostic::DiagnosticKind",
			),

			Name: String::from("DiagnosticKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Validate/Diagnostic.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Syntactic::TypeScript::Validate::Report::ReportKind",
			),

			Name: String::from("ReportKind"),

			Module: String::from(
				"Substrate/Syntactic/Source/TypeScript/Validate/Report.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Eliminate::Contract::Options::OptionsKind"),

			Name: String::from("OptionsKind"),

			Module: String::from(
				"Substrate/Eliminate/Source/Contract/Options.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Eliminate::FailureKind"),

			Name: String::from("FailureKind"),

			Module: String::from("Substrate/Eliminate/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Factory::Declaration::DeclarationKind"),

			Name: String::from("DeclarationKind"),

			Module: String::from("Substrate/Factory/Source/Declaration.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Console::TelemetrySpanKind"),

			Name: String::from("TelemetrySpanKind"),

			Module: String::from("Substrate/Console/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Console::TelemetryEventKind"),

			Name: String::from("TelemetryEventKind"),

			Module: String::from("Substrate/Console/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Console::TelemetryMetricKind"),

			Name: String::from("TelemetryMetricKind"),

			Module: String::from("Substrate/Console/Source/Carrier.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Lexical::Declare::Block::BlockKind"),

			Name: String::from("BlockKind"),

			Module: String::from("Substrate/Lexical/Source/Declare/Block.rs"),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from(
				"Lexical::Declare::Block::Declaration::DeclarationKind",
			),

			Name: String::from("DeclarationKind"),

			Module: String::from(
				"Substrate/Lexical/Source/Declare/Block/Declaration.rs",
			),

			Aliases: Vec::new(),
		},
		KindMarkerRow::Struct {
			TypeID: String::from("Lexical::Pipeline::Table::TableKind"),

			Name: String::from("TableKind"),

			Module: String::from("Substrate/Lexical/Source/Pipeline/Table.rs"),

			Aliases: Vec::new(),
		},
	]
}

/// Builds one classified `TypeDescriptor` row for one Kind marker.
pub fn Descriptor_Of(Marker: &KindMarkerRow::Struct) -> TypeDescriptor {
	let mut Descriptor = TypeDescriptor::New(
		Marker.TypeID.clone(),
		Marker.Name.clone(),
		TypeFamily::Enum::Structure,
		TypeCategory::Enum::Schema,
		MetaType::Enum::Structure,
	)
	.With_Role(TypeRole::Enum::Container)
	.With_Role(TypeRole::Enum::Subject)
	.With_Capability(Capability::Enum::Contain)
	.With_Capability(Capability::Enum::Store)
	.With_Capability(Capability::Enum::Organize)
	.With_Capability(Capability::Enum::Reference)
	.With_Parent(String::from("Schema"))
	.With_Slot(SlotDescriptor {
		Slot: Slot::Enum::Body,
		Type: String::from("Entity"),
		Required: true,
		Cardinality: 1,
		Facet: NoticeFacet::Enum::Metadata,
	})
	.With_Slot(SlotDescriptor {
		Slot: Slot::Enum::Status,
		Type: String::from("State"),
		Required: true,
		Cardinality: 1,
		Facet: NoticeFacet::Enum::Metadata,
	})
	.With_Slot(SlotDescriptor {
		Slot: Slot::Enum::Measure,
		Type: String::from("Property"),
		Required: false,
		Cardinality: 1,
		Facet: NoticeFacet::Enum::Metadata,
	})
	.With_Relation(TypeRelationRow::Struct::New(
		Marker.TypeID.clone(),
		String::from("Schema"),
		TypeRelation::Enum::IsA,
		String::from("kind-schema"),
	))
	.With_Relation(TypeRelationRow::Struct::New(
		Marker.TypeID.clone(),
		String::from("Entity"),
		TypeRelation::Enum::Contains,
		String::from("rows"),
	));

	for Alias in &Marker.Aliases {
		Descriptor = Descriptor.With_Alias(Alias.clone());
	}

	Descriptor.Body.Module = Marker.Module.clone();

	Descriptor.Body.Source = Marker.Module.clone();

	Descriptor
}

/// Builds every Substrate Kind marker descriptor row.
pub fn Kind_Descriptors() -> Vec<TypeDescriptor> {
	Kind_Markers().iter().map(Descriptor_Of).collect()
}

/// Validates that every Kind marker has one complete classified descriptor in
/// the builtin registry.
pub fn Validate_Kind_Completeness() -> Result<(), String> {
	let Markers = Kind_Markers();

	let Registry = super::Seed::Builtin_Registry();

	let mut Seen: Vec<String> = Vec::new();

	for Marker in &Markers {
		if Seen.contains(&Marker.TypeID) {
			return Err(format!(
				"kind marker {} is registered twice",
				Marker.TypeID
			));
		}

		Seen.push(Marker.TypeID.clone());

		let Some(Descriptor) = Registry.Get(&Marker.TypeID) else {
			return Err(format!(
				"kind marker {} is not registered",
				Marker.TypeID
			));
		};

		if Descriptor.Body.Family != TypeFamily::Enum::Structure
			|| Descriptor.Body.Category != TypeCategory::Enum::Schema
			|| Descriptor.Body.MetaType != MetaType::Enum::Structure
		{
			return Err(format!(
				"kind marker {} has an incomplete classification",
				Marker.TypeID
			));
		}

		if !Descriptor.Has_Role(TypeRole::Enum::Container)
			|| !Descriptor.Has_Capability(Capability::Enum::Contain)
		{
			return Err(format!(
				"kind marker {} has an incomplete role/capability profile",
				Marker.TypeID
			));
		}

		if !Descriptor.Body.Parents.iter().any(|Each| Each == "Schema") {
			return Err(format!(
				"kind marker {} has no Schema parent",
				Marker.TypeID
			));
		}

		if !Descriptor
			.Body
			.Slots
			.iter()
			.any(|Each| Each.Slot == Slot::Enum::Body)
		{
			return Err(format!(
				"kind marker {} has no typed Body slot",
				Marker.TypeID
			));
		}

		if !Descriptor.Body.Relations.iter().any(|Each| {
			Each.Relation == TypeRelation::Enum::IsA && Each.Target == "Schema"
		}) {
			return Err(format!(
				"kind marker {} has no IsA Schema relation",
				Marker.TypeID
			));
		}

		if !Descriptor
			.Body
			.Relations
			.iter()
			.any(|Each| Each.Relation == TypeRelation::Enum::Contains)
		{
			return Err(format!(
				"kind marker {} has no Contains relation",
				Marker.TypeID
			));
		}

		if Descriptor.Body.Module.is_empty()
			|| Descriptor.Body.Source.is_empty()
		{
			return Err(format!(
				"kind marker {} has no module/source provenance",
				Marker.TypeID
			));
		}
	}

	Ok(())
}

use super::{
	Capabilities::Capability,
	Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
	Descriptor::{Slot, SlotDescriptor, TypeDescriptor},
	Prelude::*,
	Relations::{TypeRelation, TypeRelationRow},
};
