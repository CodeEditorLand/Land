//! # Spatial::Carrier: canonical Container rows for spatial cells
//!
//! ## Contract
//!
//! - `CellKind` is the canonical Container subject for one S2 cell address;
//!   `CellRow = Carrier::Container<CellKind>`.
//! - `Cell_From(ID)` renders the canonical 16-hex key through
//!   `Cell::Address::Key`; `Cell_From_Key(Key)` parses it through
//!   `Cell::Address::Parse_Key`.
//!
//! ## Limits
//!
//! - Row projection only; tree arithmetic, embedding, regions and path helpers
//!   stay in the existing modules.

/// Typed body of one spatial cell row.
pub mod CellBody {
	/// One spatial cell row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierCellBody {
		/// Canonical 16-hex cell key.
		pub Key: String,

		/// 64-bit S2 cell id.
		pub ID: u64,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one spatial cell row body.
pub fn Validate_Cell(Body: &CellBody::CarrierCellBody) -> Result<(), String> {

	if Body.Key.len() != 16 {
		return Err(String::from("cell: key must be 16 lowercase hex digits"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	CellKind,

	"Cell",

	CellBody::CarrierCellBody,

	Validate_Cell
);

/// Canonical spatial cell Container row alias.
pub type CellRow = ::Carrier::Container<CellKind>;

/// Builds one canonical cell row from a 64-bit S2 cell id.
pub fn Cell_From(ID: u64) -> CellRow {

	CellKind::Row_Of(
		crate::Cell::Address::Key::Fn(ID),

		CellBody::CarrierCellBody {
			Key: crate::Cell::Address::Key::Fn(ID),
			ID,
			Provenance: String::from("Spatial::Cell"),
		},
	)
}

/// Builds one canonical cell row from a canonical 16-hex key.
pub fn Cell_From_Key(Key: &str) -> Result<CellRow, String> {

	let ID = crate::Cell::Address::Parse_Key::Fn(Key)?;

	Ok(CellKind::Row_Of(
		Key.to_string(),

		CellBody::CarrierCellBody {
			Key: Key.to_string(),
			ID,
			Provenance: String::from("Spatial::Cell"),
		},
	))
}

use ::Carrier::ContainerRow;
