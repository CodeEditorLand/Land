//! # Composite::Carrier: canonical Container rows for materials, coordinates, proposals and atlas nodes
//!
//! ## Contract
//!
//! - `MaterialKind`, `CoordinateKind`, `ProposalKind` and `AtlasNodeKind` are
//!   the canonical Container subjects for Composite values; each `*Row` alias
//!   is `Carrier::Container<*Kind>`.
//! - `AtlasNode_Parent_Link` is the canonical `Link<PartOf>` from an atlas node
//!   to its parent;
//!   `Material_From`/`Coordinate_From`/`Proposal_From`/`AtlasNode_From` project
//!   existing values.
//!
//! ## Limits
//!
//! - Row projection only; pure material, catalogue and atlas algorithms stay in
//!   the existing modules.

/// Typed body of one material row.
pub mod MaterialBody {
	/// One material row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierMaterialBody {
		/// Material name.
		pub Name: String,
		/// Owning Division label.
		pub Division: String,
		/// Operation within the Division.
		pub Operation: String,
		/// Input kind.
		pub Input: String,
		/// Output kind.
		pub Output: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one material row body.
pub fn Validate_Material(
	Body: &MaterialBody::CarrierMaterialBody,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() || Body.Division.trim().is_empty() {
		return Err(String::from(
			"material: name and division must not be empty",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	MaterialKind,
	"Material",
	MaterialBody::CarrierMaterialBody,
	Validate_Material
);
/// Canonical material Container row alias.
pub type MaterialRow = ::Carrier::Container<MaterialKind>;
/// Projects one material into its canonical Container row.
pub fn Material_From(
	Material: &crate::Material::Material::MaterialMaterial,
) -> MaterialRow {
	MaterialKind::Row_Of(
		Material.Name.clone(),
		MaterialBody::CarrierMaterialBody {
			Name: Material.Name.clone(),
			Division: Material.Division.Name().to_string(),
			Operation: Material.Operation.clone(),
			Input: Material.Input.clone(),
			Output: Material.Output.clone(),
			Provenance: String::from("Composite::Material"),
		},
	)
}

/// Typed body of one coordinate row.
pub mod CoordinateBody {
	/// One coordinate row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierCoordinateBody {
		/// Path segments from root to addressed material.
		pub Segments: Vec<String>,
		/// Slash-separated canonical text.
		pub Text: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one coordinate row body.
pub fn Validate_Coordinate(
	Body: &CoordinateBody::CarrierCoordinateBody,
) -> Result<(), String> {
	for Each in &Body.Segments {
		if Each.is_empty() {
			return Err(String::from("coordinate: segments must not be empty"));
		}
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	CoordinateKind,
	"Coordinate",
	CoordinateBody::CarrierCoordinateBody,
	Validate_Coordinate
);
/// Canonical coordinate Container row alias.
pub type CoordinateRow = ::Carrier::Container<CoordinateKind>;
/// Projects one coordinate into its canonical Container row.
pub fn Coordinate_From(
	Coordinate:&crate::Foundation::Coordinate::Coordinate::CoordinateCoordinate,
) -> CoordinateRow {
	let Text = Coordinate.Text();
	CoordinateKind::Row_Of(
		Text.clone(),
		CoordinateBody::CarrierCoordinateBody {
			Segments: Coordinate.Segments.clone(),
			Text,
			Provenance: String::from("Composite::Foundation"),
		},
	)
}

/// Typed body of one proposal row.
pub mod ProposalBody {
	/// One proposal row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierProposalBody {
		/// Stable proposal identity.
		pub ID: String,
		/// Short title.
		pub Title: String,
		/// Intent statement.
		pub Intent: String,
		/// Owning Element or namespace.
		pub Owner: String,
		/// SHA-256 over canonical text.
		pub Digest: String,
		/// Number of proposed dialects.
		pub Dialects: u64,
		/// Number of proposed exports.
		pub Exports: u64,
		/// Number of proposed atlas nodes.
		pub Nodes: u64,
		/// Free-form constraints.
		pub Constraints: Vec<String>,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one proposal row body.
pub fn Validate_Proposal(
	Body: &ProposalBody::CarrierProposalBody,
) -> Result<(), String> {
	if Body.ID.trim().is_empty()
		|| Body.Title.trim().is_empty()
		|| Body.Intent.trim().is_empty()
		|| Body.Owner.trim().is_empty()
	{
		return Err(String::from(
			"proposal: id, title, intent and owner must not be empty",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	ProposalKind,
	"Proposal",
	ProposalBody::CarrierProposalBody,
	Validate_Proposal
);
/// Canonical proposal Container row alias.
pub type ProposalRow = ::Carrier::Container<ProposalKind>;
/// Projects one proposal into its canonical Container row.
pub fn Proposal_From(
	Proposal: &crate::Structure::Proposal::Proposal::ProposalProposal,
) -> ProposalRow {
	ProposalKind::Row_Of(
		Proposal.ID.clone(),
		ProposalBody::CarrierProposalBody {
			ID: Proposal.ID.clone(),
			Title: Proposal.Title.clone(),
			Intent: Proposal.Intent.clone(),
			Owner: Proposal.Owner.clone(),
			Digest: Proposal.Digest.clone(),
			Dialects: Proposal.Dialects.len() as u64,
			Exports: Proposal.Exports.len() as u64,
			Nodes: Proposal.Nodes.len() as u64,
			Constraints: Proposal.Constraints.clone(),
			Provenance: String::from("Composite::Structure"),
		},
	)
}

/// Typed body of one atlas node row.
pub mod AtlasNodeBody {
	/// One atlas node row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierAtlasNodeBody {
		/// Stable node identity.
		pub ID: String,
		/// Node kind label.
		pub Kind: String,
		/// Parent node identity, or None for a root.
		pub Parent: Option<String>,
		/// Sorted attribute pairs.
		pub Attributes: Vec<(String, String)>,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one atlas node row body.
pub fn Validate_Atlas_Node(
	Body: &AtlasNodeBody::CarrierAtlasNodeBody,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() || Body.Kind.trim().is_empty() {
		return Err(String::from("atlas-node: id and kind must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	AtlasNodeKind,
	"AtlasNode",
	AtlasNodeBody::CarrierAtlasNodeBody,
	Validate_Atlas_Node
);
/// Canonical atlas node Container row alias.
pub type AtlasNodeRow = ::Carrier::Container<AtlasNodeKind>;
/// Projects one atlas node into its canonical Container row.
pub fn AtlasNode_From(
	Node: &crate::Structure::Atlas::Node::AtlasNode,
) -> AtlasNodeRow {
	AtlasNodeKind::Row_Of(
		Node.ID.clone(),
		AtlasNodeBody::CarrierAtlasNodeBody {
			ID: Node.ID.clone(),
			Kind: Node.Kind.clone(),
			Parent: Node.Parent.clone(),
			Attributes: Node.Attributes.clone(),
			Provenance: String::from("Composite::Structure"),
		},
	)
}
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
use ::Carrier::ContainerRow;
