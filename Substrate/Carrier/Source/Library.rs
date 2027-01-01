//! # Carrier: domain-neutral Container/Carrier algebra core
//!
//! ## Contract
//!
//! - The generic core lives here so Substrate/Store, Tabular, Fact, Rest,
//!   Maintain and Common share one owner: `Container<Subject: Kind>`
//!   row/constructor, `Notice`/`Row`/`Item` aliases, `Kind` schema trait,
//!   `Link<R>`/`Edge<R>`/`RelationKind`/markers, `Facet`/`Facets`/`FacetRow`,
//!   `Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`, `Placeholder`,
//!   `Carrier<S: Sort>`/
//!   `Entity`/`Atom`/`Universe`/`Nest`/`ContainerRef`/`ContainerGraph`/
//!   `Members`/`Children`, and the Container measurement algebra
//!   (`ContainerUnit`/`ContainerCount`/`ContainerWeight`/
//!   `ContainerRatio`/`ContainerDimension`/`ContainerMeasure`/`ContainerRange`/
//!   `ContainerDelta`/...).
//! - Alembic flows, the Alembic Register and the travel/genetic-distance
//!   benchmark live in `AlembicModel` (`AlembicFlow =
//!   Container<AlembicFlowSubject>`, `AlembicRegister =`
//!   `Container<AlembicRegisterKind>`, `AlembicBenchmark`,
//!   `AlembicBenchmarkReport`, `Seed_Rows`/ `Seed_Register`) over the same row
//!   constructor, measurement algebra, Ontology/SelfSolution projections and
//!   closed `LawKind` family (A1-A8).
//! - `Common::Notice` re-exports this crate and adds domain subjects
//!   (`SurfaceKind`, `TypeShapeKind`, `GapKind`, ...). Substrate crates depend
//!   on `Carrier`, never on Element/Common.
//! - Closed families: `NoticeStatus::Enum`, `NoticeFacet::Enum`,
//!   `ChannelKind::VocabularyChannelKindEnum`, `RelationKind::Enum`,
//!   `PlaceholderState::Enum`, `ContainerDimension::Enum`, `SortKind::Enum`,
//!   `EntityKind::Enum`, `NodeKind::Enum`; every enum carries
//!   ALL/As_Str/From_Str.
//! - Ontology layer (task-41) lives in `Source/Ontology/**` and is re-exported
//!   by this crate root and by Common.
//!
//! ## Limits
//!
//! - Declaration and typed value algebra only; persistence, derivation,
//!   generation and validation stay with Store::Derived, Maintain and the
//!   owning Elements.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Container row/constructor, Kind schema trait, core slot rows, facets and
/// channel model.
mod ContainerSchema;
/// Carrier/Sort/Entity/Atom/Universe/Nest/ContainerRef/ContainerGraph/Members/
/// Children.
mod CarrierModel;
/// Closed relation family, relation markers, RelationRow and Link<R>/Edge<R>.
mod RelationModel;
/// Typed Placeholder hole, PlaceholderState and PlaceholderFields.
mod PlaceholderModel;
/// Container single-unit measurement algebra value types.
mod MeasureModel;
/// Expanded generic Container kinds, typed row payloads and measurement rows.
mod SchemaModel;
/// Typed Container measurement rows and measurement algebra laws.
mod MeasureRowModel;
/// Closed stratified algebra law registry and typed law rows.
mod LawModel;
/// Shared typed behavior-contract helpers over the algebra (closed-family,
/// absence, ownership, measurement and law-row coverage).
mod ContractModel;
/// Term syntax, interpretation into Carrier semantics, algebra signature and
/// morphism.
mod TermModel;
/// Kind-indexed Connector and Projection descriptors.
mod ConnectorModel;
/// Canonical Functionality descriptor, family taxonomy and registry view.
mod FunctionalityModel;
/// Canonical closed-family macros
/// (`Define_Closed_Module!`/`Define_Closed_Enum!`).
mod ClosedFamilyModel;
/// Blanket row helper trait for every Kind subject.
mod RowHelperModel;
/// Alembic flows, Alembic Register view, travel/genetic-distance benchmark and
/// Alembic laws A1-A8.
mod AlembicModel;

/// Canonical Type Ontology metadata/classification layer
/// (TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeField/
/// TypeLink/TypeRelation/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/
/// UniversalType).
pub mod Ontology;

pub use ContainerSchema::*;
pub use CarrierModel::*;
pub use RelationModel::*;
pub use PlaceholderModel::*;
pub use MeasureModel::*;
pub use SchemaModel::*;
pub use MeasureRowModel::*;
pub use LawModel::*;
pub use ContractModel::*;
pub use TermModel::*;
pub use ConnectorModel::*;
pub use FunctionalityModel::*;
pub use RowHelperModel::*;
pub use AlembicModel::*;
pub use Ontology::*;

#[cfg(test)]
mod Test;
