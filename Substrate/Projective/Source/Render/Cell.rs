//! # Projective::Render::Cell: one table cell as a canonical Container row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<RenderCellKind>` row: its
//!   typed body `Body` carries `Text` and `Is_Code`.
//! - `Auto(Text)` classifies from the text-shape rule; `Code(Text)` marks
//!   inline code by its data type (a JSON array or object).
//!
//! ## Limits
//!
//! - A value row; `Cell_Text::Fn` reads it.

/// Typed body of one rendered table cell Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// Cell text.
	pub Text: String,

	/// Whether the cell is inline code by its data type.
	pub Is_Code: bool,
}

/// Validates one rendered cell row body.
pub fn Validate_Render_Cell(Body: &Body) -> Result<(), String> {
	if Body.Text.is_empty() && Body.Is_Code {
		return Err(String::from("render-cell: code cell must carry text"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	RenderCellKind,
	"RenderCell",
	Body,
	Validate_Render_Cell
);

/// Canonical rendered table cell Container row alias.
pub type Struct = ::Carrier::Container<RenderCellKind>;

/// Builds one rendered cell row from text and its code flag.
pub fn New(Text: String, Is_Code: bool) -> Struct {
	let mut Row = RenderCellKind::Row_Of(
		format!("cell/{Is_Code}/{Text}"),
		Body { Text, Is_Code },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Projective::Render"),
		..Default::default()
	};

	Row
}

/// A cell decided from the text-shape rule.
pub fn Auto(Text: String) -> Struct { New(Text, false) }

/// Inline code regardless of whitespace: a JSON array or object.
pub fn Code(Text: String) -> Struct { New(Text, true) }

use ::Carrier::ContainerRow;
