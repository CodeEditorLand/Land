//! # Store::Workaround: declared symptoms with a cause and a retirement
//!
//! ## What this is
//!
//! `Workaround` rows: one record per declared override an Element carries -
//! its kind (`Mechanism`, `Product`, `Workaround`), the regime it is active in,
//! the improper mechanism that causes it, the fix that retires it, the witness
//! that observes the symptom, and its status.
//!
//! ## Why it exists
//!
//! A workaround kept only in code is invisible debt: a walker gap becomes a
//! literal list, a digester defect becomes a hardcoded path, an owner mistake
//! becomes an env flag. Recording it as a row with `Cause` and `Retire` makes
//! the symptom reviewable, scopes it to a regime, and lets a gate fail when the
//! cause is fixed and the workaround still exists.
//!
//! Declared through `Family!` (`Projection: "workarounds"`, `Keys: Summary`).
//!
//! ## What it refuses
//!
//! - A row without an element, kind, cause or retirement condition.
//! - A row without a witness: a symptom nobody probes cannot be retired.
//! - A kind outside `Mechanism`, `Product`, `Workaround`.
//! - A status outside `Open`, `Retiring`, `Retired`.
//! - A regime token outside the declared `Backplane::Regime` axes.

Family! {

	Workaround,

	Schema: "Land.Knowledge.Workaround/dev",

	Table: Workaround,

	Title: "Workarounds",

	Projection: "workarounds",

	Keys: Summary,

	Fields {
		/// Stable identity of the workaround.
		Id: String,

		/// The Element that executes it.
		Element: String,

		/// `Mechanism`, `Product` or `Workaround`.
		Kind: String,

		/// The regimes it is active in (empty means every regime).
		Regime: Vec<String>,

		/// The module, selector or artefact it touches.
		Target: String,

		/// The mechanism that applies it (`rewrite`, `insert`, `substitute`, ...).
		Mechanism: String,

		/// The improper mechanism that causes the workaround (obligation id).
		Cause: String,

		/// The fix or check that removes it.
		Retire: String,

		/// The probe that observes the symptom in its regime.
		Witness: String,

		/// Evidence in the built output (marker, digest).
		Evidence: String,

		/// `Open`, `Retiring` or `Retired`.
		Status: String,

		/// The derivation that produced this row.
		Derivation: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		for (Field, Value) in [
			("Id", &Each.Id),

			("Element", &Each.Element),

			("Kind", &Each.Kind),

			("Cause", &Each.Cause),

			("Retire", &Each.Retire),

			("Witness", &Each.Witness),
		] {
			if Value.is_empty() {
				return Err(format!("a workaround needs a {Field}"));
			}
		}

		Backplane::Regime::Check(&Each.Regime)?;

		match Each.Kind.as_str() {
			"Mechanism" | "Product" | "Workaround" => {},

			Other => {
				return Err(format!(
					"workaround {} has unknown kind `{Other}`",

					Each.Id
				));
			},
		}

		match Each.Status.as_str() {
			"Open" | "Retiring" | "Retired" => {},

			Other => {
				return Err(format!(
					"workaround {} has unknown status `{Other}`",

					Each.Id
				));
			},
		}

		Ok(())
	},

	Message: "every workaround names its element, kind, regime, cause, retirement, witness and status",
}

/// Replace the workaround table with the records one derivation produced and
/// record the coverage counters in the projection's metadata row.
pub fn Write_With(
	Store:&std::path::Path,

	Rows:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Rows)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes = S!(Try(serde_json::to_vec(&Metadata)))?;

		let mut Meta = S!(Try(Write_Txn.open_table(crate::Table::Metadata)))?;

		S!(Try(Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)))?;
	}

	S!(Try(Write_Txn.commit()))?;

	Ok(Count)
}

/// Resolve every workaround row's `Cause` (`Family/Id`) against the declared
/// rows: `Obligation`, `Need` (keyed by tool) or `Decision`. Returns the
/// unresolved causes by row id; an empty list means every cause resolves.
pub fn Unresolved(Store:&std::path::Path) -> Result<Vec<String>, String> {
	let Rows = Read(Store)?;

	let Obligations = crate::Obligation::Read(Store)?;

	let Needs = crate::Need::Read(Store)?;

	let Decisions = crate::Decision::Read(Store)?;

	let mut Out:Vec<String> = Vec::new();

	for Each in Rows {
		let Some((Family, Id)) = Each.Cause.split_once('/') else {
			Out.push(format!(
				"{}: cause `{}` is not `Family/Id`",
				Each.Id, Each.Cause
			));

			continue;
		};

		let Known = match Family {
			"Obligation" => Obligations.iter().any(|One| One.Id == Id),

			"Need" => Needs.iter().any(|One| One.Tool == Id),

			"Decision" => Decisions.iter().any(|One| One.Id == Id),

			_ => false,
		};

		if !Known {
			Out.push(format!(
				"{}: cause `{}` does not resolve",
				Each.Id, Each.Cause
			));
		}
	}

	Ok(Out)
}

/// Workaround rows whose `Obligation` cause is `Closed` while the row is not
/// `Retired`: the fix landed, so the row and its code must be gone.
pub fn Stale(Store:&std::path::Path) -> Result<Vec<String>, String> {
	let Rows = Read(Store)?;

	let Obligations = crate::Obligation::Read(Store)?;

	let mut Out:Vec<String> = Vec::new();

	for Each in Rows {
		if Each.Status == "Retired" {
			continue;
		}

		let Some(("Obligation", Id)) = Each.Cause.split_once('/') else {
			continue;
		};

		if let Some(One) = Obligations.iter().find(|One| One.Id == Id) {
			if One.Status == "Closed" {
				Out.push(format!(
					"{}: cause `{}` is Closed but the workaround is {}",
					Each.Id, Each.Cause, Each.Status
				));
			}
		}
	}

	Ok(Out)
}

/// Count workaround rows per Element: the census the projection reports and
/// the retirement gate expects to shrink, never grow.
pub fn Census(Store:&std::path::Path) -> Result<Vec<(String, usize)>, String> {
	let Rows = Read(Store)?;

	let mut Map:std::collections::BTreeMap<String, usize> =
		std::collections::BTreeMap::new();

	for Each in Rows {
		*Map.entry(Each.Element).or_default() += 1;
	}

	Ok(Map.into_iter().collect())
}
