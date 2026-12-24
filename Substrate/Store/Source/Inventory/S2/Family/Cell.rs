//! # LibraryStore::Inventory::S2::Family::Cell: one S2 cell as an address in the store
//!
//! ## Contract
//!
//! - `S2Cell` rows `{ Cell, Parent, Level, Face, Token, Kind, Family, Ref,
//!   Digest }` MUST record one canonical 16-hex cell and its parent, level,
//!   face, token, kind, owning `Family/Ref`; rows are self-sealing.
//! - A cell without a key or not 16 hex digits, a level/face/token disagreeing
//!   with the key, a wrong parent or a mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - Pure u64 address algebra; no S2 crate needed.
//! - Parent contains descendants (`range_min..=range_max` is a redb range
//!   scan); children are ordered.

Family! {

	S2Cell,

	Schema: "Land.Knowledge.S2Cell/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Cell::Const,

	Title: "S2Cells",

	Projection: "s2_cells",

	Key_Mode: Summary,

	Field {
		/// The canonical key: 16 lowercase hex digits of the 64-bit cell id.
		Cell: String,

		/// The parent cell's key, empty for a face root.
		Parent: String,

		/// The cell level (0..=30).
		Level: u8,

		/// The S2 face (0..=5).
		Face: u8,

		/// The S2 token (hex with trailing zeros trimmed).
		Token: String,

		/// What the cell addresses (`Atom`, `Shape`, `Key`, `File`, ...).
		Kind: String,

		/// The owning family (`Route`, `Element`, ...).
		Family: String,

		/// The owning row's key.
		Ref: String,

		/// SHA-256 over `Cell|Parent|Level|Face|Token|Kind|Family|Ref`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Cell.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 cell",

			&[("Cell", &Each.Cell), ("Kind", &Each.Kind)],
		)?;

		let ID = Spatial::Cell::Address::Parse_Key::Fn(&Each.Cell)?;

		if Each.Level != Spatial::Cell::Address::Level::Fn(ID) {
			return Err(format!(
				"S2 cell `{}` level {} != key level {}",

				Each.Cell,

				Each.Level,

				Spatial::Cell::Address::Level::Fn(ID)
			));
		}

		if Each.Face != Spatial::Cell::Address::Face::Fn(ID) {
			return Err(format!(
				"S2 cell `{}` face {} != key face {}",

				Each.Cell,

				Each.Face,

				Spatial::Cell::Address::Face::Fn(ID)
			));
		}

		let Expected_Parent = S!(Spatial::Cell::Tree::Parent::Fn(ID).map(Spatial::Cell::Address::Key::Fn) |> Default);

		if Each.Parent != Expected_Parent {
			return Err(format!(
				"S2 cell `{}` parent `{}` != expected `{Expected_Parent}`",

				Each.Cell, Each.Parent
			));
		}

		let Expected_Token = Spatial::Cell::Address::Token::Fn(ID);

		if Each.Token != Expected_Token {
			return Err(format!(
				"S2 cell `{}` token `{}` != expected `{Expected_Token}`",

				Each.Cell, Each.Token
			));
		}

		Operational::Seal::Sealed::Fn(
			"S2 cell",

			&Each.Cell,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 cell names its key, parent, level, face, token, kind, family, ref and digest",
}

#[path = "Cell/Digest_For.rs"]
pub mod Digest_For;

#[path = "Cell/Defaults_Decl.rs"]
pub mod Defaults_Decl;

