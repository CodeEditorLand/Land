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

crate::Family! {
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
