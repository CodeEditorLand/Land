//! # LibraryStore::Foundation::Family: one declaration per record family
//!
//! ## Contract
//!
//! - `Family!` MUST expand a family declaration to `Type`, `Key`, `Defaults`,
//!   `Validate`, `Write`, `Read`, `Consistent` and a `Descriptor` row.
//! - `Family::All::Fn` MUST be the registry checks, keys and renderers read
//!   instead of naming families by hand.
//! - `Family::Write_With::Fn` MUST replace one family table through its
//!   generated `Write` and record the scan counters in the projection's
//!   metadata row. `Write_Rows` MUST insert only rows whose stored bytes
//!   differ, remove keys the write no longer owns and leave unchanged rows
//!   untouched, while keeping the canonical digest, projection metadata and
//!   commitlog write set identical to a full replace. The canonical digest
//!   streams the encoded rows in sorted-index order without cloning the table.
//! - `Family::Row_Diff::Plan::New` MUST sort the encoded rows' indices once and
//!   compute the canonical digest in that order through
//!   `Hosted::Digest::Rows::Builder`; `Row_Diff::Apply` MUST be the one shared
//!   changed-key pass (insert differing rows, remove keys the write no longer
//!   owns) used by `Write_Active` and `Derived::Publish`, with no second key
//!   set or encoded-row copy.
//! - `Family::Replace_Encoded::Fn` MUST replace one table's encoded rows inside
//!   the active transaction, touching only changed rows and removing keys the
//!   rows no longer own.
//! - A descriptor's `Count` and `IDs` MUST read redb's stored row count and
//!   stored keys without decoding any row; `Eval` MUST look one key up directly
//!   instead of scanning the table.
//! - `Family::Snapshot::Fn` MUST open the store once and serve many family
//!   digest, count, key and stored-digest lookups from one read transaction;
//!   inside an active write transaction or read scope it MUST join that
//!   transaction/scope instead of opening the store again.
//! - `Family::Snapshot::Read_Scope::Enter` MUST own one shared read snapshot
//!   for every family read primitive while it is alive, so one check run opens
//!   the store read-only once.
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

	static Read_Active:RefCell<Option<Snapshot::FamilySnapshotType>> =
		const { RefCell::new(None) };
}

#[path = "Family/Codec.rs"]
pub mod Codec;

#[path = "Family/Record_Commitlog.rs"]
pub mod Record_Commitlog;

#[path = "Family/Clear_Events.rs"]
pub mod Clear_Events;

#[path = "Family/Non_Durable.rs"]
pub mod Non_Durable;

#[path = "Family/Txn.rs"]
pub mod Txn;

#[path = "Family/Write_Rows.rs"]
pub mod Write_Rows;

#[path = "Family/Write_Active.rs"]
pub mod Write_Active;

#[path = "Family/Read_Rows.rs"]
pub mod Read_Rows;

#[path = "Family/Read_Range.rs"]
pub mod Read_Range;

#[path = "Family/Read_Metadata.rs"]
pub mod Read_Metadata;

#[path = "Family/Write_Metadata.rs"]
pub mod Write_Metadata;

#[path = "Family/Write_With.rs"]
pub mod Write_With;

#[path = "Family/Set_Digest.rs"]
pub mod Set_Digest;

#[path = "Family/Has_Row.rs"]
pub mod Has_Row;

#[path = "Family/Public.rs"]
pub mod Public;

#[path = "Family/Internal.rs"]
pub mod Internal;

#[path = "Family/All.rs"]
pub mod All;

#[path = "Family/In_Txn.rs"]
pub mod In_Txn;

#[path = "Family/Txn_Write.rs"]
pub mod Txn_Write;

#[path = "Family/Write_Encoded.rs"]
pub mod Write_Encoded;

#[path = "Family/Replace_Encoded.rs"]
pub mod Replace_Encoded;

#[path = "Family/Select.rs"]
pub mod Select;

#[path = "Family/Sort_By.rs"]
pub mod Sort_By;

#[path = "Family/Row_Diff.rs"]
pub mod Row_Diff;

#[path = "Family/Table_Digest.rs"]
pub mod Table_Digest;

#[path = "Family/Stored_Digest.rs"]
pub mod Stored_Digest;

#[path = "Family/Rehash.rs"]
pub mod Rehash;

#[path = "Family/Snapshot.rs"]
pub mod Snapshot;

#[path = "Family/Count_Rows.rs"]
pub mod Count_Rows;

#[path = "Family/Read_Keys.rs"]
pub mod Read_Keys;

#[path = "Family/Read_Row.rs"]
pub mod Read_Row;

/// The compile-time table name of one family table definition.
pub fn Table_Name(
	Table:TableDefinition<'static, &'static str, &'static [u8]>,
) -> &'static str {

	String::leak(Table.name().to_string())
}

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
			let Some(Each) = crate::Foundation::Family::Read_Row::Fn::<Type>(
				Store,

				$Table,

				ID,
			)? else {
				return Ok(None);
			};

			let Value = S!(Try(serde_json::to_value(&Each)))?;

			let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

			Out.Text(&format!(
				"{} {}",

				stringify!($Name),

				Each.Key()
			));

			for Field in &[$( stringify!($Field) ),*] {
				let Text = match Value.get(*Field) {
					Some(serde_json::Value::String(Text)) => Text.clone(),

					Some(serde_json::Value::Array(Item)) => Item
						.iter()
						.map(|One| match One {
							serde_json::Value::String(Text) => Text.clone(),

							Other => Other.to_string(),
						})
						.collect::<Vec<_>>()
						.join(","),

					Some(Other) => Other.to_string(),

					None => String::new(),
				};

				Out.Text(&format!(" {}={}", Field.to_lowercase(), Text));
			}

			Ok(Some(Out.Finish()))
		}

		pub fn Descriptor() -> Tabular::Record::Descriptor::RecordDescriptor {
			let Key_Mode = {
				#[allow(unused_mut, unused_assignments)]
				let mut Mode =
					Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode::Full;

				$( Mode =
					Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode::$Keys; )?

				Mode
			};

			let Type = Tabular::Record::Descriptor::Ontology::Build(
				Tabular::Record::Descriptor::Ontology::Inputs {
					Name:stringify!($Name),

					Schema:SCHEMA,

					Table:$crate::Foundation::Family::Table_Name($Table),

					Subject:concat!("Substrate/Store::", stringify!($Name)),

					Shard:$crate::Shard::Of::Module(module_path!()),

					Reads:&[stringify!($Name)],

					Message:$Message,

					Title:$Title,

					Projection:None $(.or(Some($Projection)))?,

					Visibility:{
						#[allow(unused_mut, unused_assignments)]
						let mut V = "Public";

						$( V = stringify!($Visibility); )?

						V
					},

					Event:false $(|| $Event)?,

					Field:&[$( stringify!($Field) ),*],

					Check:concat!(stringify!($Name), "_Consistent"),

					Key_Mode:Key_Mode.As_Str(),
				},
			);

			Tabular::Record::Descriptor::RecordDescriptor::New(
				Type,

				$Table,

				Tabular::Record::Descriptor::Hooks {
					Count:|Store: &std::path::Path| {
						crate::Foundation::Family::Count_Rows::Fn(Store, $Table)
					},

					IDs:|Store: &std::path::Path| {
						crate::Foundation::Family::Read_Keys::Fn(Store, $Table)
					},

					Rows:JSON_Rows,

					Eval:Eval,

					Consistent:Consistent,
				},
			)
		}
	};
}

use std::{cell::RefCell, path::Path, sync::OnceLock};

use redb::{ReadableDatabase, ReadableTable, TableDefinition, TableHandle};

use serde::{Serialize, de::DeserializeOwned};
