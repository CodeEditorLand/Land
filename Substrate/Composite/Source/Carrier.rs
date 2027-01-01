//! # Composite::Carrier: canonical Container rows for materials, coordinates, proposals and atlas nodes
//!
//! ## Contract
//!
//! - The canonical Container subjects are owned by their modules:
//!   `Material::Material::MaterialKind`,
//!   `Foundation::Coordinate::Coordinate::CoordinateKind`,
//!   `Structure::Proposal::Proposal::ProposalKind` and
//!   `Structure::Atlas::Node::AtlasNodeKind`; each `*Row` alias here aliases
//!   the owning module's canonical `Struct` row without a parallel body copy.
//! - `AtlasNode_Parent_Link` is the canonical `Link<PartOf>` from an atlas node
//!   row to its parent.
//!
//! ## Limits
//!
//! - Alias and relation projection only; row bodies, operations and validation
//!   live in the owning modules.

/// Canonical material Kind alias.
pub type MaterialKind = crate::Material::Material::MaterialKind;

/// Canonical material Container row alias.
pub type MaterialRow = crate::Material::Material::Struct;

/// Canonical coordinate Kind alias.
pub type CoordinateKind =
	crate::Foundation::Coordinate::Coordinate::CoordinateKind;

/// Canonical coordinate Container row alias.
pub type CoordinateRow = crate::Foundation::Coordinate::Coordinate::Struct;

/// Canonical proposal Kind alias.
pub type ProposalKind = crate::Structure::Proposal::Proposal::ProposalKind;

/// Canonical proposal Container row alias.
pub type ProposalRow = crate::Structure::Proposal::Proposal::Struct;

/// Canonical atlas node Kind alias.
pub type AtlasNodeKind = crate::Structure::Atlas::Node::AtlasNodeKind;

/// Canonical atlas node Container row alias.
pub type AtlasNodeRow = crate::Structure::Atlas::Node::Struct;

/// Canonical PartOf link from an atlas node row to its parent, when it has one.
pub fn AtlasNode_Parent_Link(
	Node: &AtlasNodeRow,
) -> Option<::Carrier::Link<::Carrier::PartOf>> {
	let Parent = Node.Body.Parent.clone()?;

	Some(::Carrier::Link::New(
		Node.NoticeID.clone(),
		Parent,
		String::from("parent"),
	))
}
