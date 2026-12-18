//! # Store::Mined: an unclaimed AST motif the scan counted
//!
//! ## What this is
//!
//! `Mined` rows: `{ Motif, Count, Modules, Sample, Claimed }` - a structural
//! motif the single source pass saw and no `FactKind` claims: the callee or
//! member name, how many times it occurs, in how many modules, and one sample
//! line. The queue of candidate fact kinds is derived from this table, never
//! invented.
//!
//! Declared through `Family!` (`Projection: "mined"`).
//!
//! ## Why it exists
//!
//! The row shape, table and projection are declared once here; `Family!`
//! derives the typed read/write surface so no caller re-declares them.
//!
//! ## What it refuses
//!
//! - A row that does not match the declared fields: refused at write by the
//!   generated `Family!` surface.
//! - A fact kind invented outside this table: the candidate queue is derived
//!   from the mined rows, never invented.

Family! {

	Mined,

	Schema: "Land.Knowledge.Mined/dev",

	Table: Mined,

	Title: "Mined",

	Projection: "mined",

	Fields {
		Motif: String,

		Count: u64,

		Modules: u64,

		Sample: String,

		Claimed: bool,
	},

	Key: |Each: &Type| Each.Motif.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Motif.is_empty() {
			return Err(String::from("a mined motif needs a name"));
		}

		Ok(())
	},

	Message: "every mined motif names itself, its count, modules, sample and claimed flag",
}

/// Mark one mined motif claimed (a `Decision` or `FactKind` took it); returns
/// the row.
pub fn Claim(Store:&std::path::Path, Motif:&str) -> Result<Type, String> {
	let mut Rows = Read(Store)?;

	let Index = S!(Let_Some(Rows.iter().position(|Each| Each.Motif == Motif), Index, {
		return Err(format!("mined motif `{Motif}` is absent"));
	}));

	Rows[Index].Claimed = true;

	let One = Rows[Index].clone();

	Write(Store, &Rows)?;

	Ok(One)
}
