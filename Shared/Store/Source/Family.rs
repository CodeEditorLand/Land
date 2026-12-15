//! # Store::Family: one declaration per record family
//!
//! ## What this is
//!
//! The `Family!` declaration: a family names its schema, its table, its
//! fields, its key, its defaults and its validation, and the macro expands to
//! the `Type` struct, `Key`, `Defaults`, `Validate`, `Write`, `Read`,
//! `Consistent` and a `Descriptor` row. `Family::All` is the registry the
//! checks, the keys and the renderers read instead of naming families by hand.
//!
//! ## Why it exists
//!
//! Every family used to repeat the same ~150 lines of table open, scoped
//! replace, JSON encode/decode, sort and field validation, and each check was
//! written out again in `Check::Run`. One declaration makes a new family a
//! declaration plus a registration line, and makes "every family has a
//! consistent check" a question over the registry rather than a hope.
//!
//! ## What it refuses
//!
//! - A row that fails the family's validation: refused at write and reported
//!   by `Consistent`.
//! - A family without a check: `Every_Family_Has_A_Consistent_Check` names it.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// One family's declaration: what it is, where it lives, and how to check it.
pub struct Descriptor {
	/// The family name (`Error`, `Terminal`, ...).
	pub Name:&'static str,

	/// The record schema id the family writes.
	pub Schema:&'static str,

	/// The table the rows live in.
	pub Table:TableDefinition<'static, &'static str, &'static [u8]>,

	/// The crate path the family belongs to (`Shared/Store::Error`).
	pub Subject:&'static str,

	/// The tables this family's check reads.
	pub Reads:&'static [&'static str],

	/// What the family's consistent check asserts.
	pub Message:&'static str,

	/// The check id (`Error_Consistent`).
	pub Check:&'static str,

	/// Number of rows the family currently holds.
	pub Count:fn(&Path) -> Result<usize, String>,

	/// The keys the family contributes to `Keys::Collect`.
	pub Ids:fn(&Path) -> Result<Vec<String>, String>,

	/// Every row that fails validation, as `(subject, reason)`.
	pub Consistent:fn(&Path) -> Result<Vec<(String, String)>, String>,
}

/// Replace a table's rows with the validated, JSON-encoded rows.
pub fn Write_Rows<T:Serialize>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Rows:&[T],

	Key:impl Fn(&T) -> String,

	Validate:impl Fn(&T) -> Result<(), String>,
) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut Table = Write.open_table(At).map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = Table
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for One in Keys {
			Table.remove(One.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
			Validate(Each)?;

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			Table
				.insert(Key(Each).as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Read every row of a table, decoded and sorted by key.
pub fn Read_Rows<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Key:impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<T> = Vec::new();

	if let Ok(Table) = Read.open_table(At) {
		for Each in Table.iter().map_err(|Problem| format!("{Problem}"))? {
			let (RowKey, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:T =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("row `{}`: {Problem}", RowKey.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| Key(A).cmp(&Key(B)));

	Ok(Out)
}

/// The registry of declared families. A new family is one `Family!`
/// declaration and one line here.
pub fn All() -> Vec<Descriptor> {
	vec![crate::Error::Descriptor()]
}

/// Declare one record family: struct, key, defaults, validation, table
/// read/write, consistency check and its descriptor row.
#[macro_export]
macro_rules! Family {
	(
		$Name:ident,
		Schema: $Schema:literal,
		Table: $Table:ident,
		Fields { $( $Field:ident : $Ty:ty ),* $(,)? },
		Key: $Key:expr,
		Defaults: $Defaults:expr,
		Validate: $Validate:expr,
		Message: $Message:literal $(,)?
	) => {
		pub const SCHEMA:&str = $Schema;

		#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
		pub struct Type {
			$( pub $Field : $Ty ,)*
		}

		impl Type {
			pub fn Key(&self) -> String { ($Key)(self) }
		}

		pub fn Defaults() -> Vec<Type> { $Defaults }

		pub fn Validate(Each:&Type) -> Result<(), String> { ($Validate)(Each) }

		pub fn Write(Store:&std::path::Path, Rows:&[Type]) -> Result<usize, String> {
			$crate::Family::Write_Rows(
				Store,
				$crate::Table::$Table,
				Rows,
				|Each: &Type| Each.Key(),
				|Each: &Type| Validate(Each),
			)
		}

		pub fn Read(Store:&std::path::Path) -> Result<Vec<Type>, String> {
			$crate::Family::Read_Rows(
				Store,
				$crate::Table::$Table,
				|Each: &Type| Each.Key(),
			)
		}

		pub fn Consistent(
			Store:&std::path::Path,
		) -> Result<Vec<(String, String)>, String> {
			let mut Out:Vec<(String, String)> = Vec::new();

			for Each in Read(Store)? {
				if let Err(Why) = Validate(&Each) {
					Out.push((Each.Key(), Why));
				}
			}

			Ok(Out)
		}

		pub fn Descriptor() -> $crate::Family::Descriptor {
			$crate::Family::Descriptor {
				Name: stringify!($Name),

				Schema: SCHEMA,

				Table: $crate::Table::$Table,

				Subject: concat!("Shared/Store::", stringify!($Name)),

				Reads: &[stringify!($Name)],

				Message: $Message,

				Check: concat!(stringify!($Name), "_Consistent"),

				Count: |Store: &std::path::Path| Read(Store).map(|Rows| Rows.len()),

				Ids: |Store: &std::path::Path| {
					Read(Store).map(|Rows| Rows.into_iter().map(|Each| Each.Key()).collect())
				},

				Consistent: Consistent,
			}
		}
	};
}
