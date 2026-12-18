//! # Store::S2Cell: one S2 cell as an address in the store
//!
//! ## What this is
//!
//! `S2Cell` rows: `{ Cell, Parent, Level, Face, Token, Kind, Family, Ref,
//! Digest }` - one S2 cell key in the canonical 16-hex form, with its parent
//! key, level, face, S2 token, the kind of thing it addresses and the
//! `Family/Ref` of the owning row. The row is self-sealing.
//!
//! ## Why it exists
//!
//! S2 gives one hierarchical, totally ordered key: a parent cell contains all
//! descendants (`range_min..=range_max` is a redb range scan), the children are
//! ordered, and a cover is a canonical set of cells. The helpers here are the
//! pure u64 arithmetic of that layout (no S2 crate needed for the address
//! algebra): level, face, parent, token and the 16-hex key.
//!
//! ## What it refuses
//!
//! - A cell without a key, or a key that is not 16 hex digits.
//! - A level or face that disagrees with the key.
//! - A parent that is not the key's parent, or a token that disagrees.
//! - A digest that does not match the row.

Family! {

	S2Cell,

	Schema: "Land.Knowledge.S2Cell/dev",

	Table: S2Cell,

	Title: "S2Cells",

	Projection: "s2_cells",

	Keys: Summary,

	Fields {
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
		crate::Seal::Require(
			"an S2 cell",

			&[("Cell", &Each.Cell), ("Kind", &Each.Kind)],
		)?;

		let Id = Parse_Key(&Each.Cell)?;

		if Each.Level != Level(Id) {
			return Err(format!(
				"S2 cell `{}` level {} != key level {}",

				Each.Cell,

				Each.Level,

				Level(Id)
			));
		}

		if Each.Face != Face(Id) {
			return Err(format!(
				"S2 cell `{}` face {} != key face {}",

				Each.Cell,

				Each.Face,

				Face(Id)
			));
		}

		let Expected_Parent = Parent(Id).map(Key).unwrap_or_default();

		if Each.Parent != Expected_Parent {
			return Err(format!(
				"S2 cell `{}` parent `{}` != expected `{Expected_Parent}`",

				Each.Cell, Each.Parent
			));
		}

		let Expected_Token = Token(Id);

		if Each.Token != Expected_Token {
			return Err(format!(
				"S2 cell `{}` token `{}` != expected `{Expected_Token}`",

				Each.Cell, Each.Token
			));
		}

		crate::Seal::Sealed(
			"S2 cell",

			&Each.Cell,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 cell names its key, parent, level, face, token, kind, family, ref and digest",
}

/// The canonical key of a 64-bit S2 cell id: 16 lowercase hex digits, whose
/// lexicographic order equals the numeric (S2 range) order.
pub fn Key(Id:u64) -> String { format!("{Id:016x}") }

/// Parse a canonical 16-hex cell key back to the 64-bit id.
pub fn Parse_Key(Cell:&str) -> Result<u64, String> {
	if Cell.len() != 16 || !Cell.chars().all(|Each| Each.is_ascii_hexdigit()) {
		return Err(format!("S2 cell key `{Cell}` is not 16 hex digits"));
	}

	u64::from_str_radix(Cell, 16)
		.map_err(|Why| format!("S2 cell key `{Cell}` does not parse: {Why}"))
}

/// The level of a cell id: 30 minus half the trailing-zero count of its
/// lowest set bit (the sentinel bit at `2 * (30 - level)`).
pub fn Level(Id:u64) -> u8 {
	let Lsb = Id & Id.wrapping_neg();

	let Tz = Lsb.trailing_zeros();

	30u8.saturating_sub((Tz / 2) as u8)
}

/// The S2 face of a cell id (top three bits).
pub fn Face(Id:u64) -> u8 { (Id >> 61) as u8 }

/// The parent cell id, or `None` for a face root (level 0).
pub fn Parent(Id:u64) -> Option<u64> {
	let Level = Level(Id);

	if Level == 0 {
		return None;
	}

	let Lsb = Id & Id.wrapping_neg();

	let Parent_Lsb = Lsb << 2;

	Some((Id & !((Parent_Lsb << 1) - 1)) | Parent_Lsb)
}

/// The child cell at `Index` (`0..=3`) of `Parent`, or an error at level 30.
/// Child `i` replaces the parent's sentinel bit with `2 * i + 1` at the next
/// two-bit position: `child = parent - lsb + (2i + 1) * (lsb >> 2)`.
pub fn Child(Parent:u64, Index:u8) -> Result<u64, String> {
	if Index > 3 {
		return Err(format!("S2 child index {Index} is not 0..=3"));
	}

	if Level(Parent) >= 30 {
		return Err(format!("S2 cell {Parent:016x} is at level 30"));
	}

	let Lsb = Parent & Parent.wrapping_neg();

	let Child_Lsb = Lsb >> 2;

	Ok(Parent - Lsb + (2 * u64::from(Index) + 1) * Child_Lsb)
}

/// FNV-1a 64-bit hash of a string: the deterministic embedding input.
pub fn Hash(Text:&str) -> u64 {
	let mut Hash = 0xcbf29ce484222325u64;

	for Byte in Text.as_bytes() {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x100000001b3);
	}

	Hash
}

/// Walk from the face-0 root down `Levels` levels, two bits of `Hash` per
/// level (top bits first): the deterministic cell embedding of a text.
pub fn Cell_Of_Hash(Hash:u64, Levels:u8) -> u64 {
	let Levels = Levels.min(30);

	let mut Cell = 1u64 << 60;

	for Step in 0..Levels {
		let Shift = 62u32.saturating_sub(u32::from(Step) * 2);

		let Index = ((Hash >> Shift) & 0b11) as u8;

		Cell = Child(Cell, Index).unwrap_or(Cell);
	}

	Cell
}

/// The canonical 16-hex cell key of `Text` at `Levels` levels under the
/// face-0 root: the deterministic address of a name in the store.
pub fn Key_Of(Text:&str, Levels:u8) -> String {
	Key(Cell_Of_Hash(Hash(Text), Levels))
}

/// Whether `Cell` is inside the subtree of `Parent` (same face, level at or
/// below `Parent`): the cell's numeric range contains it.
pub fn Contains(Parent:u64, Cell:u64) -> bool {
	if Face(Parent) != Face(Cell) {
		return false;
	}

	let Lsb = Parent & Parent.wrapping_neg();

	let Min = Parent - (Lsb - 1);

	let Max = Parent + (Lsb - 1);

	Cell >= Min && Cell <= Max
}

/// The inclusive key bounds of a cell's subtree for a range scan:
/// `(key(min), key(max))`.
pub fn Range(Cell:u64) -> (String, String) {
	let Lsb = Cell & Cell.wrapping_neg();

	(Key(Cell - (Lsb - 1)), Key(Cell + (Lsb - 1)))
}

/// The inclusive key bounds of `Text`'s subtree at `Levels` levels.
pub fn Range_Of(Text:&str, Levels:u8) -> (String, String) {
	Range(Cell_Of_Hash(Hash(Text), Levels))
}

/// Levels each hierarchy path part contributes: four levels = eight bits of
/// the part's hash, so a path prefix is the parent cell.
pub const Part_Levels:u8 = 4;

/// The deterministic cell of a hierarchy path: each part contributes
/// `Part_Levels` levels from its hash, so `[A]` is the ancestor of `[A, B]`.
/// Refuses a path deeper than the 30 available levels.
pub fn Cell_Of_Path(Parts:&[&str]) -> Result<u64, String> {
	if Parts.len() * usize::from(Part_Levels) > 30 {
		return Err(format!(
			"path of {} parts exceeds the 30 S2 levels",
			Parts.len()
		));
	}

	let mut Cell = 1u64 << 60;

	for Part in Parts {
		let Hash = Hash(Part);

		for Step in 0..Part_Levels {
			let Shift = 62u32.saturating_sub(u32::from(Step) * 2);

			let Index = ((Hash >> Shift) & 0b11) as u8;

			Cell = Child(Cell, Index)?;
		}
	}

	Ok(Cell)
}

/// The canonical key of a hierarchy path (see `Cell_Of_Path`).
pub fn Key_Of_Path(Parts:&[&str]) -> Result<String, String> {
	Ok(Key(Cell_Of_Path(Parts)?))
}

/// The S2 token of a cell id: lowercase hex with trailing zeros trimmed.
pub fn Token(Id:u64) -> String {
	format!("{Id:016x}").trim_end_matches('0').to_string()
}

/// SHA-256 over the cell's key, parent, level, face, token, kind, family and
/// ref.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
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
		let Id = (Face << 61) | (1u64 << 60);

		let mut Each = Type {
			Cell:Key(Id),

			Parent:String::new(),

			Level:0,

			Face:Face as u8,

			Token:Token(Id),

			Kind:String::from("Root"),

			Family:String::from("S2Cell"),

			Ref:format!("Face/{Face}"),

			Digest:String::new(),
		};

		Each.Digest = Digest_For(&Each);

		Out.push(Each);
	}

	Out
}
