//! # Projective::Render::Plan: what a projection owner declares
//!
//! ## Contract
//!
//! - `RenderPlanRow` is the canonical `Carrier::Container<ProjectionPlanKind>`
//!   row: its typed body `Body` carries `Element`, `Title`, `Destination`,
//!   `Selection` and the owned `Columns` rows.
//! - `New(Element, Title, Destination, Selection, Columns)` builds one plan row
//!   with identity `plan/<Title>` and the `Projective::Render` origin.
//!
//! ## Limits
//!
//! - The owner names its columns and templates (domain knowledge stays with the
//!   owner); this module owns rendering, digesting and gating.

/// Typed body of one projection plan Container row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
	/// Owning Element.
	pub Element: String,

	/// Projection title.
	pub Title: String,

	/// The destination the projection is rendered for (`app`, `headless`,
	/// `inspection`, `revision`), or empty when destination-neutral.
	pub Destination: String,

	/// The selection (`Composition+Host`) the projection was rendered
	/// under, or empty when selection-neutral.
	pub Selection: String,

	/// Column rows in order.
	pub Columns: Vec<super::Column::RenderColumn>,
}

/// Validates one projection plan row body.
pub fn Validate_Projection_Plan(Body: &Body) -> Result<(), String> {
	if Body.Element.trim().is_empty() || Body.Title.trim().is_empty() {
		return Err(String::from(
			"projection-plan: element and title must not be empty",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ProjectionPlanKind,
	"ProjectionPlan",
	Body,
	Validate_Projection_Plan
);

/// Canonical projection plan Container row alias.
pub type RenderPlanRow = ::Carrier::Container<ProjectionPlanKind>;

/// Builds one projection plan row from its declared columns.
pub fn New(
	Element: &str,

	Title: &str,

	Destination: &str,

	Selection: &str,

	Columns: &[(&str, &str)],
) -> RenderPlanRow {
	let Columns: Vec<super::Column::RenderColumn> = Columns
		.iter()
		.map(|(Header, Template)| super::Column::New(Header, Template))
		.collect();

	let mut Row = ProjectionPlanKind::Row_Of(
		format!("plan/{Title}"),
		Body {
			Element: Element.to_string(),
			Title: Title.to_string(),
			Destination: Destination.to_string(),
			Selection: Selection.to_string(),
			Columns,
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Projective::Render"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
