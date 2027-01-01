//! # LibraryStore::Knowledge::Mined: an unclaimed AST motif the scan counted
//!
//! ## Contract
//!
//! - `Mined` rows `{ Motif, Count, Modules, Sample, Claimed }` MUST record one
//!   structural motif seen by the source pass and unclaimed by `FactKind`.
//! - Rows MUST be declared through `Family!` (`Projection: "mined"`); a row not
//!   matching declared fields MUST be refused at write.
//! - A fact kind MUST NOT be invented outside this table; the candidate queue
//!   is derived from mined rows.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - The scan owns counts and samples.

Family! {

	Mined,

	Schema: "Land.Knowledge.Mined/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Mined::Const,

	Title: "Mined",

	Projection: "mined",

	Field {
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
pub fn Claim(Store: &std::path::Path, Motif: &str) -> Result<Type, String> {
	let mut Row = Read(Store)?;

	let Index =
		S!(Let_Some(Row.iter().position(|Each| Each.Motif == Motif), Index, {
			return Err(format!("mined motif `{Motif}` is absent"));
		}));

	Row[Index].Claimed = true;

	let One = Row[Index].clone();

	Write(Store, &Row)?;

	Ok(One)
}
