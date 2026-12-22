//! # LibraryStore::S2::Cell: one S2 cell as an address in the store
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

	Table: S2Cell,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"an S2 cell",

			&[("Cell", &Each.Cell), ("Kind", &Each.Kind)],
		)?;

		let ID = Spatial::Cell::Parse_Key(&Each.Cell)?;

		if Each.Level != Spatial::Cell::Level(ID) {
			return Err(format!(
				"S2 cell `{}` level {} != key level {}",

				Each.Cell,

				Each.Level,

				Spatial::Cell::Level(ID)
			));
		}

		if Each.Face != Spatial::Cell::Face(ID) {
			return Err(format!(
				"S2 cell `{}` face {} != key face {}",

				Each.Cell,

				Each.Face,

				Spatial::Cell::Face(ID)
			));
		}

		let Expected_Parent = S!(Spatial::Cell::Parent(ID).map(Spatial::Cell::Key) |> Default);

		if Each.Parent != Expected_Parent {
			return Err(format!(
				"S2 cell `{}` parent `{}` != expected `{Expected_Parent}`",

				Each.Cell, Each.Parent
			));
		}

		let Expected_Token = Spatial::Cell::Token(ID);

		if Each.Token != Expected_Token {
			return Err(format!(
				"S2 cell `{}` token `{}` != expected `{Expected_Token}`",

				Each.Cell, Each.Token
			));
		}

		Operational::Seal::Sealed(
			"S2 cell",

			&Each.Cell,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 cell names its key, parent, level, face, token, kind, family, ref and digest",
}

pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[
		&Each.Cell,

		&Each.Parent,

		&Each.Token,

		&Each.Kind,

		&Each.Family,

		&Each.Ref,

		&Each.Level.to_string(),

		&Each.Face.to_string(),
	])
}

/// The six face root cells (level 0): the roots of the address hierarchy.
fn Defaults_Decl() -> Vec<Type> {

	let mut Out:Vec<Type> = Vec::new();

	for Face in 0..6u64 {
		let ID = (Face << 61) | (1u64 << 60);

		let mut Each = Type {
			Cell:Spatial::Cell::Key(ID),

			Digest:String::new(),

			Face:Face as u8,

			Family:String::from("S2Cell"),

			Kind:String::from("Root"),

			Level:0,

			Parent:String::new(),

			Ref:format!("Face/{Face}"),

			Token:Spatial::Cell::Token(ID),
		};

		Each.Digest = Digest_For(&Each);

		Out.push(Each);
	}

	Out
}
