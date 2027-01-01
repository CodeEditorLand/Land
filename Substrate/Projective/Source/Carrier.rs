//! # Projective::Carrier: canonical Container rows for projections, plans, columns and cells
//!
//! ## Contract
//!
//! - `ProjectionKind` is the canonical Container subject for one committed
//!   projection; `Projection_From(Dir, File, Text)` derives the digest through
//!   `File::Digest_Of` and builds one row.
//! - `ProjectionPlanKind`/`ProjectionColumnKind`/`RenderCellKind` are owned by
//!   `Render::Plan`/`Render::Column`/`Render::Cell` (their `CarrierProjectionBody` is the
//!   Kind::Body); the aliases here re-export them without a parallel body copy.
//!
//! ## Limits
//!
//! - Row projection and aliases only; file writing, gating and table rendering
//!   stay in the existing modules.

/// Typed body of one committed projection row.
pub mod ProjectionBody {
	/// One projection row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierProjectionBody {
		/// Owning directory.
		pub Directory: String,

		/// Projection file name.
		pub File: String,

		/// Rendered text.
		pub Text: String,

		/// SHA-256 digest of the rendered text.
		pub Digest: String,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one projection row body.
pub fn Validate_Projection(
	Body: &ProjectionBody::CarrierProjectionBody,
) -> Result<(), String> {

	if Body.File.trim().is_empty() {
		return Err(String::from("projection: file name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ProjectionKind,

	"Projection",

	ProjectionBody::CarrierProjectionBody,

	Validate_Projection
);

/// Canonical projection Container row alias.
pub type ProjectionRow = ::Carrier::Container<ProjectionKind>;

/// Builds one canonical projection row from its directory, file name and
/// rendered text.
pub fn Projection_From(
	Directory: &str,

	File: &str,

	Text: &str,
) -> ProjectionRow {

	ProjectionKind::Row_Of(
		format!("{Directory}/{File}"),

		ProjectionBody::CarrierProjectionBody {
			Directory: Directory.to_string(),
			File: File.to_string(),
			Text: Text.to_string(),
			Digest: crate::File::Digest_Of::Fn(Text),
			Provenance: String::from("Projective"),
		},
	)
}

/// Canonical projection plan Kind alias.
pub type ProjectionPlanKind = crate::Render::Plan::ProjectionPlanKind;

/// Canonical projection plan Container row alias.
pub type ProjectionPlanRow = crate::Render::Plan::RenderPlanRow;

/// Canonical projection column Kind alias.
pub type ProjectionColumnKind = crate::Render::Column::ProjectionColumnKind;

/// Canonical projection column Container row alias.
pub type ProjectionColumnRow = crate::Render::Column::RenderColumn;

/// Canonical rendered table cell Kind alias.
pub type RenderCellKind = crate::Render::Cell::RenderCellKind;

/// Canonical rendered table cell Container row alias.
pub type RenderCellRow = crate::Render::Cell::Struct;

use ::Carrier::ContainerRow;
