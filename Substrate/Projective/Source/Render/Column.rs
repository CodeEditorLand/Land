//! # Projective::Render::Column: one column of a projection
//!
//! ## Contract
//!
//! - `RenderColumn` is the canonical `Carrier::Container<ProjectionColumnKind>`
//!   row: its typed body `Body` carries `Header` and `Template` (with `{Field}`
//!   placeholders); `New(Header, Template)` builds one column row.
//!
//! ## Limits
//!
//! - A value row; `Table::Fn` assembles the table from it.

/// Typed body of one projection column Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// Column header.
	pub Header: String,

	/// Column template with `{Field}` placeholders.
	pub Template: String,
}

/// Validates one projection column row body.
pub fn Validate_Projection_Column(Body: &Body) -> Result<(), String> {
	if Body.Header.trim().is_empty() {
		return Err(String::from(
			"projection-column: header must not be empty",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ProjectionColumnKind,
	"ProjectionColumn",
	Body,
	Validate_Projection_Column
);

/// Canonical projection column Container row alias.
pub type RenderColumn = ::Carrier::Container<ProjectionColumnKind>;

/// Builds one projection column row from its header and template.
pub fn New(Header: &str, Template: &str) -> RenderColumn {
	let mut Row = ProjectionColumnKind::Row_Of(
		Header.to_string(),
		Body { Header: Header.to_string(), Template: Template.to_string() },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Projective::Render"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
