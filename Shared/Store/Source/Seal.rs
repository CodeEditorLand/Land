//! # Store::Seal: the shared validation and sealing helpers
//!
//! ## What this is
//!
//! The four checks every family validation repeats: required fields
//! (`Require`), a value in a closed set (`One_Of`), a self-sealing digest
//! (`Sealed`), the digest convention (`Digest`), and a row-exists lookup
//! (`Known`).
//!
//! ## Why it exists
//!
//! Every self-sealing family carried its own `for (Field, Value)` loop, its own
//! `matches!` list, its own `Digest_Of(&format!(...))` and its own
//! `!= Computed` branch. Extracted once, a family's `Validate` is the fields,
//! the kinds and the seal; a message change is one edit, not one per family.
//!
//! ## What it refuses
//!
//! - A missing field: `<Subject> needs a <Field>`.
//! - A value outside its set: `<Subject> `<Id>` has unknown <Field> `<Value>``.
//! - A digest that does not match: `<Subject> `<Id>` digest `<Stored>` !=
//!   computed `<Computed>``.
//! - An absent row: `Known` answers `false` (a caller turns it into a refusal
//!   naming the row).

/// Join the parts with `|` and hash them: the family digest convention.
pub fn Digest(Parts:&[&str]) -> String {
	crate::Model::Digest_Of(&Parts.join("|"))
}

/// Require every named field to be non-empty:
/// `<Subject> needs a <Field>`.
pub fn Require(
	Subject:&str,
	Values:&[(&str, &str)],
) -> Result<(), String> {
	for (Field, Value) in Values {
		if Value.is_empty() {
			return Err(format!("{Subject} needs a {Field}"));
		}
	}

	Ok(())
}

/// Require a value to be one of the allowed names:
/// `<Subject> `<Id>` has unknown <Field> `<Value>``.
pub fn One_Of(
	Subject:&str,
	Id:&str,
	Field:&str,
	Value:&str,
	Allowed:&[&str],
) -> Result<(), String> {
	if Allowed.contains(&Value) {
		return Ok(());
	}

	Err(format!(
		"{Subject} `{Id}` has unknown {Field} `{Value}`"
	))
}

/// Verify a self-sealing row: the stored digest equals the computed one.
pub fn Sealed(
	Subject:&str,
	Id:&str,
	Stored:&str,
	Computed:&str,
) -> Result<(), String> {
	if Stored == Computed {
		return Ok(());
	}

	Err(format!(
		"{Subject} `{Id}` digest `{Stored}` != computed `{Computed}`"
	))
}

/// Whether a row exists in a table by key; an absent store answers `false`
/// (the caller turns that into a refusal naming the row).
pub fn Known(
	Store:&std::path::Path,
	Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,
	Id:&str,
) -> bool {
	crate::Family::Has_Row(Store, Table, Id).unwrap_or(false)
}
