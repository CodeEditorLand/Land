//! # Carrier::Test::Law::Connector_And_Projection_Descriptors_Round_Trip_And_Validate: connector and projection descriptor contracts
//!
//! ## Contract
//!
//! - `ConnectorKind` and `ProjectionKind` are closed families: every code
//!   round-trips through `As_Str`/`From_Str`, empty and unknown codes refuse,
//!   and the default kind is a family member.
//! - `Connector = Container<ConnectorSubject>` carries `ConnectorFields { Kind,
//!   From, To, Protocol, Boundary }`; `Validate_Connector` refuses an empty
//!   source, target or protocol and keeps the crossed boundary identity
//!   optional.
//! - `Projection = Container<ProjectionSubject>` carries `ProjectionFields {
//!   Kind, Source, Target, Generator, Realization, Idempotent, Digest }`;
//!   `Validate_Projection` refuses an empty source, target, generator,
//!   realization or digest.
//!
//! ## Limits
//!
//! - Pure descriptor construction and validation; runtime connectors,
//!   boundaries and generators stay with their owning Substrate and Maintain
//!   crates.

use Carrier::{
	Connector,
	ConnectorFields,
	ConnectorKind,
	Projection,
	ProjectionFields,
	ProjectionKind,
};

fn Connector_Row(
	Kind: ConnectorKind::Enum,

	From: &str,

	To: &str,

	Protocol: &str,

	Boundary: &str,
) -> Connector {
	Connector::From_Body(
		String::from("Connector:ipc"),
		ConnectorFields::Struct {
			Kind,
			From: From.to_string(),
			To: To.to_string(),
			Protocol: Protocol.to_string(),
			Boundary: Boundary.to_string(),
		},
	)
}

fn Projection_Row(
	Kind: ProjectionKind::Enum,

	Source: &str,

	Target: &str,

	Generator: &str,

	Realization: &str,

	Idempotent: bool,

	Digest: &str,
) -> Projection {
	Projection::From_Body(
		String::from("Projection:rust"),
		ProjectionFields::Struct {
			Kind,
			Source: Source.to_string(),
			Target: Target.to_string(),
			Generator: Generator.to_string(),
			Realization: Realization.to_string(),
			Idempotent,
			Digest: Digest.to_string(),
		},
	)
}

#[test]
fn Round_Trip_Connector_And_Projection_Kind_Families() {
	for Kind in ConnectorKind::Enum::ALL {
		assert_eq!(ConnectorKind::Enum::From_Str(Kind.As_Str()), Some(*Kind));
	}

	assert_eq!(ConnectorKind::Enum::From_Str(""), None);

	assert_eq!(ConnectorKind::Enum::From_Str("Unknown"), None);

	assert_eq!(ConnectorKind::Enum::default(), ConnectorKind::Enum::Relation);

	for Kind in ProjectionKind::Enum::ALL {
		assert_eq!(ProjectionKind::Enum::From_Str(Kind.As_Str()), Some(*Kind));
	}

	assert_eq!(ProjectionKind::Enum::From_Str(""), None);

	assert_eq!(ProjectionKind::Enum::From_Str("Unknown"), None);

	assert_eq!(ProjectionKind::Enum::default(), ProjectionKind::Enum::Rust);
}

#[test]
fn Validate_Connector_And_Projection_Descriptors_And_Refuse_Invalid_Rows() {
	let Connector_Value = Connector_Row(
		ConnectorKind::Enum::Protocol,
		"Sky",
		"Mountain",
		"IPC",
		"Hosted::Boundary::Descriptor:ipc",
	);

	assert!(Connector_Value.Validate().is_ok());

	assert_eq!(Connector_Value.NoticeID, "Connector:ipc");

	assert_eq!(Connector_Value.Body.Kind, ConnectorKind::Enum::Protocol);

	assert_eq!(Connector_Value.Body.From, "Sky");

	assert_eq!(Connector_Value.Body.To, "Mountain");

	assert_eq!(Connector_Value.Body.Protocol, "IPC");

	assert_eq!(
		Connector_Value.Body.Boundary,
		"Hosted::Boundary::Descriptor:ipc"
	);

	assert!(
		Connector_Row(
			ConnectorKind::Enum::Relation,
			"Sky",
			"Mountain",
			"IPC",
			""
		)
		.Validate()
		.is_ok(),
		"the crossed boundary identity is optional"
	);

	assert!(
		Connector_Row(ConnectorKind::Enum::Protocol, "", "Mountain", "IPC", "")
			.Validate()
			.is_err()
	);

	assert!(
		Connector_Row(ConnectorKind::Enum::Protocol, "Sky", "  ", "IPC", "")
			.Validate()
			.is_err()
	);

	assert!(
		Connector_Row(ConnectorKind::Enum::Protocol, "Sky", "Mountain", "", "")
			.Validate()
			.is_err()
	);

	let Projection_Value = Projection_Row(
		ProjectionKind::Enum::Rust,
		"Carrier::Ontology::TypeDescriptor",
		"Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs",
		"Maintain::Codegen::Transport",
		"Maintain",
		true,
		"sha256:0123456789abcdef",
	);

	assert!(Projection_Value.Validate().is_ok());

	assert_eq!(Projection_Value.NoticeID, "Projection:rust");

	assert_eq!(Projection_Value.Body.Kind, ProjectionKind::Enum::Rust);

	assert_eq!(
		Projection_Value.Body.Source,
		"Carrier::Ontology::TypeDescriptor"
	);

	assert_eq!(
		Projection_Value.Body.Target,
		"Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs"
	);

	assert_eq!(Projection_Value.Body.Generator, "Maintain::Codegen::Transport");

	assert_eq!(Projection_Value.Body.Realization, "Maintain");

	assert!(Projection_Value.Body.Idempotent);

	assert_eq!(Projection_Value.Body.Digest, "sha256:0123456789abcdef");

	for (Source, Target, Generator, Realization, Digest) in [
		("", "Target", "Generator", "Maintain", "digest"),
		("Carrier", "", "Generator", "Maintain", "digest"),
		("Carrier", "Target", "", "Maintain", "digest"),
		("Carrier", "Target", "Generator", "", "digest"),
		("Carrier", "Target", "Generator", "Maintain", ""),
	] {
		assert!(
			Projection_Row(
				ProjectionKind::Enum::Rust,
				Source,
				Target,
				Generator,
				Realization,
				true,
				Digest,
			)
			.Validate()
			.is_err()
		);
	}

	assert!(
		Projection::From_Body(
			String::from("Projection:default"),
			ProjectionFields::Struct::default(),
		)
		.Validate()
		.is_err()
	);
}
