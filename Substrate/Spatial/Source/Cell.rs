//! # Spatial::Cell: pure S2 cell address algebra
//!
//! ## Contract
//!
//! - Cell keys MUST be canonical 16-hex u64; `Parse_Key` MUST refuse anything
//!   else.
//! - `Parent`/`Child`/`Contains`/`Range` MUST implement the u64 S2 layout with
//!   no external S2 crate.
//! - `Cell_Of_Path` MUST derive a cell from path parts deterministically;
//!   `Cover` MUST sort/dedup valid 16-hex keys into a comma-joined cover,
//!   `Path_Cells` MUST split `>`-joined paths in order, and
//!   `Validate_Path`/`Validate_Region` MUST parse every cell key and refuse the
//!   first invalid one.
//!
//! ## Limits
//!
//! - Pure u64 arithmetic only; no store or family rows.
//! - Row validation and `Digest_For` stay in `Store::S2::Cell`.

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

	if Lsb == 0 {
		return Err(format!("S2 cell {Parent:016x} is not a valid cell id"));
	}

	let Child_Lsb = Lsb >> 2;

	Ok(Parent - Lsb + (2 * u64::from(Index) + 1) * Child_Lsb)
}

/// FNV-1a 64-bit hash of a string: the deterministic embedding input.
pub fn Hash(Text:&str) -> u64 {

	let mut Hash = 0xCBF29CE484222325u64;

	for Byte in Text.as_bytes() {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x100000001B3);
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

	if Lsb == 0 {
		return false;
	}

	let Min = Parent - (Lsb - 1);

	let Max = Parent + (Lsb - 1);

	Cell >= Min && Cell <= Max
}

/// The inclusive key bounds of a cell's subtree for a range scan:
/// `(key(min), key(max))`.
pub fn Range(Cell:u64) -> (String, String) {

	let Lsb = Cell & Cell.wrapping_neg();

	if Lsb == 0 {
		return (Key(Cell), Key(Cell));
	}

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

/// Sort and dedup cell keys into a canonical comma-joined cover.
pub fn Cover(Cells:&[String]) -> String {

	let mut Sorted:Vec<String> =
		Cells.iter().filter(|Each| Parse_Key(Each).is_ok()).cloned().collect();

	Sorted.sort();

	Sorted.dedup();

	Sorted.join(",")
}

/// The path's cells, in path order.
pub fn Path_Cells(Path:&str) -> Vec<String> {

	Path.split('>').filter(|Each| !Each.is_empty()).map(String::from).collect()
}

/// Parse every cell in a `>`-joined path, refusing the first bad key.
pub fn Validate_Path(Path:&str) -> Result<(), String> {

	for Cell in Path_Cells(Path) {
		Parse_Key(&Cell)?;
	}

	Ok(())
}

/// Parse every cell in a comma-joined region, refusing the first bad key.
pub fn Validate_Region(Region:&str) -> Result<(), String> {

	for Cell in Region.split(',').filter(|Each| !Each.is_empty()) {
		Parse_Key(Cell)?;
	}

	Ok(())
}
