//! # LibraryStore::Foundation::Family: one declaration per record family
//!
//! ## Contract
//!
//! - `Family!` MUST expand a family declaration to `Type`, `Key`, `Defaults`,
//!   `Validate`, `Write`, `Read`, `Consistent` and a `Descriptor` row.
//! - `Family::All::Fn` MUST be the registry checks, keys and renderers read instead
//!   of naming families by hand.
//! - `Family::Write_With::Fn` MUST replace one family table through its generated
//!   `Write` and record the scan counters in the projection's metadata row.
//! - `Family::Set_Digest::Fn` MUST seal a row set as SHA-256 over sorted
//!   `ID|Digest` lines.
//! - A row failing validation MUST be refused at write and reported by
//!   `Consistent`; a family without a check MUST be named by
//!   `Every_Family_Has_A_Consistent_Check`.
//!
//! ## Limits
//!
//! - Declaration macro plus generic read/write engine only; concrete families
//!   live in their own modules.
//! - No second registry and no hand-written per-family read/write.

use std::{cell::RefCell, path::Path, sync::OnceLock};

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Serialize, de::DeserializeOwned};

// The active write transaction of the current thread: a `Write_Rows` (or a
// reducer driving several writes) owns the transaction; every write and hook
// dispatch inside joins it, and an error drops it uncommitted so the whole
// unit rolls back.
thread_local! {
	static Active:RefCell<Option<redb::WriteTransaction>> =
		const { RefCell::new(None) };

	static Pending_Events:RefCell<
		Vec<TableDefinition<'static, &'static str, &'static [u8]>>,

	> = const { RefCell::new(Vec::new()) };

	static Pending_Writes:RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub mod Record_Commitlog;

pub mod Clear_Events;

pub mod Non_Durable;

pub mod Txn;

pub mod Write_Rows;

pub mod Write_Active;

pub mod Read_Rows;

pub mod Read_Range;

pub mod Read_Metadata;

pub mod Write_Metadata;

pub mod Write_With;

pub mod Set_Digest;

pub mod Has_Row;

pub mod Public;

pub mod Internal;

pub mod All;

pub mod In_Txn;

pub mod Txn_Write;

pub mod Write_Encoded;

pub mod Select;

pub mod Sort_By;

pub mod Digest_Rows;

pub mod Table_Digest;

pub mod Stored_Digest;

pub mod Rehash;

/// Declare one record family: struct, key, defaults, validation, table
/// read/write, consistency check and its descriptor row.
#[macro_export]
macro_rules! Family {

	(
		$Name:ident,

		Schema: $Schema:literal,

		Table: $Table:path,

		Title: $Title:literal,

		$(Projection: $Projection:literal,)?
		$(Visibility: $Visibility:ident,)?
		$(Event: $Event:literal,)?
		$(Key_Mode: $Keys:ident,)?
		$(Append: $Append:literal,)?
		$(Scope_By: $Scope_By:ident,)?
		Field { $( $(#[$Field_Meta:meta])* $Field:ident : $Ty:ty ),* $(,)? },

		Key: $Key:expr,

		Defaults: $Defaults:expr,

		Validate: $Validate:expr,

		Message: $Message:literal $(,)?
	) => {
		pub const SCHEMA:&str = $Schema;

		#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
		pub struct Type {
			$( $(#[$Field_Meta])* pub $Field : $Ty ,)*
		}

		impl Type {
			pub fn Key(&self) -> String { ($Key)(self) }
		}

		pub fn Defaults() -> Vec<Type> { $Defaults }

		pub fn Validate(Store:&std::path::Path, Each:&Type) -> Result<(), String> {
			($Validate)(Store, Each)
		}

		pub fn Write(Store:&std::path::Path, Rows:&[Type]) -> Result<usize, String> {
			$crate::Foundation::Family::Write_Rows::Fn(
				Store,

				stringify!($Name),

				$Table,

				Rows,

				|Each: &Type| Each.Key(),

				|Store: &std::path::Path, Each: &Type| Validate(Store, Each),

				None $(.or(Some(($Projection, SCHEMA))))?,

				false $(|| $Append)?,

				None $(.or(Some((|Each: &Type| Each.$Scope_By.clone()) as fn(&Type) -> String)))?,

				false $(|| $Event)?,
			)
		}

		pub fn Read(Store:&std::path::Path) -> Result<Vec<Type>, String> {
			$crate::Foundation::Family::Read_Rows::Fn(
				Store,

				$Table,

				|Each: &Type| Each.Key(),
			)
		}

		pub fn Consistent(
			Store:&std::path::Path,
		) -> Result<Vec<(String, String)>, String> {
			let mut Out:Vec<(String, String)> = Vec::new();

			for Each in Read(Store)? {
				if let Err(Why) = Validate(Store, &Each) {
					Out.push((Each.Key(), Why));
				}
			}

			Ok(Out)
		}

		pub fn JSON_Rows(
			Store:&std::path::Path,
		) -> Result<Vec<serde_json::Value>, String> {
			let mut Out:Vec<serde_json::Value> = Vec::new();

			for Each in Read(Store)? {
				Out.push(
					S!(Try(serde_json::to_value(&Each)))?,
				);
			}

			Ok(Out)
		}

		pub fn Eval(
			Store:&std::path::Path,

			ID:&str,
		) -> Result<Option<String>, String> {
			for Each in Read(Store)? {
				if Each.Key() == ID {
					let Value = S!(Try(serde_json::to_value(&Each)))?;

					let mut Out = Hosted::Text::Builder::Struct::New();

					Out.Text(&format!(
						"{} {}",

						stringify!($Name),

						Each.Key()
					));

					for Field in &[$( stringify!($Field) ),*] {
						let Text = match Value.get(*Field) {
							Some(serde_json::Value::String(Text)) => {
								Text.clone()
							},

							Some(serde_json::Value::Array(Item)) => Item
								.iter()
								.map(|One| match One {
									serde_json::Value::String(Text) => {
										Text.clone()
									},

									Other => Other.to_string(),
								})
								.collect::<Vec<_>>()
								.join(","),

							Some(Other) => Other.to_string(),

							None => String::new(),
						};

						Out.Text(&format!(
							" {}={}",

							Field.to_lowercase(),

							Text
						));
					}

					return Ok(Some(Out.Finish()));
				}
			}

			Ok(None)
		}

		pub fn Descriptor() -> Tabular::Record::Descriptor::Struct {
			Tabular::Record::Descriptor::Struct {
				Name: stringify!($Name),

				Schema: SCHEMA,

				Table: $Table,

				Subject: concat!("Substrate/Store::", stringify!($Name)),

				Reads: &[stringify!($Name)],

				Message: $Message,

				Title: $Title,

				Projection: None $(.or(Some($Projection)))?,

				Visibility: {
					#[allow(unused_mut, unused_assignments)]
					let mut V = "Public";

					$( V = stringify!($Visibility); )?

					V
				},

				Event: false $(|| $Event)?,

				Field: &[$( stringify!($Field) ),*],

				Check: concat!(stringify!($Name), "_Consistent"),

				Count: |Store: &std::path::Path| Read(Store).map(|Rows| Rows.len()),

				IDs: |Store: &std::path::Path| {
					Read(Store).map(|Rows| Rows.into_iter().map(|Each| Each.Key()).collect())
				},

				Key_Mode: {
					#[allow(unused_mut, unused_assignments)]
					let mut Mode =
						Tabular::Record::Descriptor::Key_Mode::Enum::Full;

					$( Mode =
						Tabular::Record::Descriptor::Key_Mode::Enum::$Keys; )?

					Mode
				},

				Rows: JSON_Rows,

				Eval: Eval,

				Consistent: Consistent,
			}
		}
	};
}
