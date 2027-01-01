//! # Carrier::ConnectorModel: kind-indexed Connector and Projection descriptors
//!
//! ## Contract
//!
//! - `Connector = Container<ConnectorSubject>` is the kind-indexed connector
//!   descriptor: `ConnectorFields::Struct { Kind, From, To, Protocol, Boundary
//!   }`; the relational class uses `Link<R>` instead, and the opt-in crossing
//!   descriptor is owned by `Hosted::Boundary::Descriptor`.
//!   `Validate_Connector` refuses an empty source, target or protocol;
//!   `Boundary` is the optional crossed boundary identity.
//! - `Projection = Container<ProjectionSubject>` is the projection descriptor:
//!   `ProjectionFields::Struct { Kind, Source, Target, Generator, Realization,
//!   Idempotent, Digest }`; projections are homomorphisms of the Notice/Link
//!   graph and never hand-maintained inventories.
//!   `Validate_Projection` refuses an empty source, target, generator,
//!   realization or digest.
//! - Closed families `ConnectorKind::Enum` and `ProjectionKind::Enum` carry
//!   ALL/As_Str/From_Str.
//!
//! ## Limits
//!
//! - Descriptor rows only; connector runtime behavior, boundaries and
//!   generators stay with their owning Substrate and Maintain crates.

// Closed connector kind.
crate::Define_Closed_Module!(
	ConnectorKind,

	Default = Relation,

	Relation,

	Transport,

	Channel,

	Protocol,

	Projection,

	Generator,

	Validator,

	Resolver
);

/// Connector body fields: kind, source, target, protocol and boundary identity.
pub mod ConnectorFields {
	use crate::ConnectorKind;

	/// One kind-indexed connector descriptor.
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
		/// Closed connector kind.
		pub Kind: ConnectorKind::Enum,
		/// Source endpoint label.
		pub From: String,
		/// Target endpoint label.
		pub To: String,
		/// Protocol label.
		pub Protocol: String,
		/// Boundary descriptor identity crossed by this connector.
		pub Boundary: String,
	}
}

/// Validates one connector descriptor: non-empty source, target and protocol;
/// the crossed boundary identity stays optional.
pub fn Validate_Connector(
	Body: &ConnectorFields::Struct,
) -> Result<(), String> {
	if Body.From.trim().is_empty() {
		return Err(String::from("connector: source must not be empty"));
	}
	if Body.To.trim().is_empty() {
		return Err(String::from("connector: target must not be empty"));
	}
	if Body.Protocol.trim().is_empty() {
		return Err(String::from("connector: protocol must not be empty"));
	}
	Ok(())
}
crate::Define_Container_Kind!(
	ConnectorSubject,
	"Connector",
	ConnectorFields::Struct,
	Validate_Connector
);
/// Typed connector descriptor: `Connector = Container<ConnectorSubject>`.
pub type Connector = crate::Container<ConnectorSubject>;

// Closed projection kind.
crate::Define_Closed_Module!(
	ProjectionKind,
	Default = Rust,
	Rust,
	TypeScript,
	DTO,
	Dispatch,
	Graph,
	Gate,
	Catalog,
	Documentation,
	Node,
	BuildArtifact,
	Test
);
/// Projection body fields: kind, source, target, generator and digest.
pub mod ProjectionFields {
	use crate::ProjectionKind;
	/// One projection descriptor.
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
		/// Closed projection kind.
		pub Kind: ProjectionKind::Enum,
		/// Source descriptor or graph identity.
		pub Source: String,
		/// Target artifact identity.
		pub Target: String,
		/// Owning generator identity.
		pub Generator: String,
		/// Owning realization identity that emits this projection.
		pub Realization: String,
		/// Whether the projection is idempotent (L10 projection
		/// functoriality).
		pub Idempotent: bool,
		/// Content digest of the last emitted projection.
		pub Digest: String,
	}
}
/// Validates one projection descriptor: non-empty
/// source/target/generator/realization and a non-empty digest.
pub fn Validate_Projection(
	Body: &ProjectionFields::Struct,
) -> Result<(), String> {
	if Body.Source.trim().is_empty() {
		return Err(String::from("projection: source must not be empty"));
	}
	if Body.Target.trim().is_empty() {
		return Err(String::from("projection: target must not be empty"));
	}
	if Body.Generator.trim().is_empty() {
		return Err(String::from("projection: generator must not be empty"));
	}
	if Body.Realization.trim().is_empty() {
		return Err(String::from("projection: realization must not be empty"));
	}
	if Body.Digest.trim().is_empty() {
		return Err(String::from("projection: digest must not be empty"));
	}
	Ok(())
}
crate::Define_Container_Kind!(
	ProjectionSubject,
	"Projection",
	ProjectionFields::Struct,
	Validate_Projection
);
/// Typed projection descriptor: `Projection = Container<ProjectionSubject>`.
pub type Projection = crate::Container<ProjectionSubject>;
