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
//! - A row that fails the family's validation: refused at write and reported by
//!   `Consistent`.
//! - A family without a check: `Every_Family_Has_A_Consistent_Check` names it.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Serialize, de::DeserializeOwned};

/// How a family contributes to `Keys::Collect`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Keys_Mode {
	/// One key per row (the default).
	Full,

	/// One key per table: `<Count>@<digest12>` over the sorted row keys.
	Summary,

	/// No keys.
	None,
}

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

	/// The projection stem the family renders under (`Errors`).
	pub Title:&'static str,

	/// The projection name the family writes metadata under (`errors`), when
	/// declared.
	pub Projection:Option<&'static str>,

	/// The field names in declaration order.
	pub Fields:&'static [&'static str],

	/// The check id (`Error_Consistent`).
	pub Check:&'static str,

	/// Number of rows the family currently holds.
	pub Count:fn(&Path) -> Result<usize, String>,

	/// The keys the family contributes to `Keys::Collect`.
	pub Ids:fn(&Path) -> Result<Vec<String>, String>,

	/// How the family contributes to `Keys::Collect` (`Full` by default).
	pub Keys:Keys_Mode,

	/// The rows as JSON values, for the generic `Model::Family` renderer.
	pub Rows:fn(&Path) -> Result<Vec<serde_json::Value>, String>,

	/// One row formatted as `Family key field=value ...`, for `Eval`.
	pub Eval:fn(&Path, &str) -> Result<Option<String>, String>,

	/// Every row that fails validation, as `(subject, reason)`.
	pub Consistent:fn(&Path) -> Result<Vec<(String, String)>, String>,
}

/// Replace a table's rows with the validated, JSON-encoded rows. When
/// `Projection` names `(projection, schema)`, the same transaction writes the
/// `Metadata/<projection>` row `{ Schema, Scope: "global" }`.
pub fn Write_Rows<T:Serialize>(
	Store:&Path,

	Name:&str,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Rows:&[T],

	Key:impl Fn(&T) -> String,

	Validate:impl Fn(&Path, &T) -> Result<(), String>,

	Projection:Option<(&'static str, &'static str)>,

	Append:bool,

	Scope:Option<fn(&T) -> String>,
) -> Result<usize, String> {
	// Validate before opening the write transaction: a cross-table validation
	// reads other tables, and redb refuses a second handle on the same file
	// while one is open.
	for Each in Rows {
		Validate(Store, Each)?;
	}

	// Two rows with the same key would silently overwrite one another: refused
	// before the write transaction opens.
	let mut Seen:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in Rows {
		let At = Key(Each);

		if !Seen.insert(At.clone()) {
			return Err(format!(
				"duplicate key `{At}`: a family table holds one row per key"
			));
		}
	}

	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Table = S!(Try(Write.open_table(At)))?;

		let Range = S!(Try(Table.iter()))?;

		let Keys:Vec<String> = S!(
			Range
				|> Filtered_Map(|Each| {
					Each.ok().map(|(Key, _)| Key.value().to_string())
				})
				|> Collect
		);

		if !Append {
			// `Scope` names a field whose value is the key's first segment:
			// only rows owned by the incoming rows' scopes are replaced, the
			// other scopes in the same table survive.
			let Owners:Option<std::collections::BTreeSet<String>> = Scope
				.map(|Scope| Rows.iter().map(|Each| Scope(Each)).collect());

			for One in Keys {
				if let Some(Owners) = &Owners {
					let First = One.split('/').next().unwrap_or("");

					if !Owners.contains(First) {
						continue;
					}
				}

				S!(Try(Table.remove(One.as_str())))?;
			}
		}

		for Each in Rows {
			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			S!(Try(Table.insert(Key(Each).as_str(), Bytes.as_slice())))?;
		}

		if let Some((Projection_Name, Schema)) = Projection {
			let Metadata =
				serde_json::json!({ "Schema": Schema, "Scope": "global" });

			let Bytes = S!(Try(serde_json::to_vec(&Metadata)))?;

			let mut Meta = S!(Try(Write.open_table(crate::Table::Metadata)))?;

			S!(Try(Meta.insert(
				crate::Table::Metadata_For(Projection_Name).as_str(),
				Bytes.as_slice(),
			)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n` (read back from the open
			// table so an appending write hashes the whole journal, not just
			// the new rows).
			let Digest_Input:Vec<(String, Vec<u8>)> = if Append {
				// An appending write keeps the other rows: hash what the table
				// holds.
				let mut Out = Vec::new();

				for Each in S!(Try(Table.iter()))? {
					let (Key, Value) = S!(Try(Each))?;

					Out.push((Key.value().to_string(), Value.value().to_vec()));
				}

				Out
			} else {
				// A replacing write leaves the table equal to `Rows`.
				Rows.iter()
					.map(|Each| {
						(
							Key(Each),
							serde_json::to_vec(Each).unwrap_or_default(),
						)
					})
					.collect()
			};

			let Digest = Digest_Rows(Digest_Input);

			let Digest_Row = serde_json::json!({ "Digest": Digest });

			let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

			// Keep the prior digest observable: the previous version's digest
			// is recorded beside the new one before it is replaced.
			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let Prior:Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			if let Some(Prior) = Prior {
				S!(Try(Meta.insert(
					format!("Metadata/{Projection_Name}/previous").as_str(),
					Prior.as_slice(),
				)))?;

				// The version chain: every digest this table ever held, oldest
				// first, bounded to the last 32 entries. A reader can walk the
				// chain to see which version a digest belonged to.
				let History_Key = format!("Metadata/{Projection_Name}/history");

				let mut History:Vec<String> =
					match S!(Try(Meta.get(History_Key.as_str())))? {
						Some(Value) => {
							serde_json::from_slice(Value.value())
								.unwrap_or_default()
						},

						None => Vec::new(),
					};

				let Prior_Digest:String = S!(Digest(&Prior, "Digest"));

				if !Prior_Digest.is_empty() {
					History.push(Prior_Digest);

					if History.len() > 32 {
						let Start = History.len() - 32;

						History.drain(..Start);
					}

					let Bytes = S!(Try(serde_json::to_vec(&History)))?;

					S!(Try(
						Meta.insert(History_Key.as_str(), Bytes.as_slice())
					))?;
				}
			}

			S!(Try(Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())))?;
		}
	}

	S!(Try(Write.commit()))?;

	// Release the writer handle before dispatch: a hook runs a reducer that
	// opens its own write handle on the same store.
	drop(Inner);

	// The write is committed: run the reducers attached to this family
	// (`After` / `Write`) through the one dispatcher. A hook failure is
	// reported, never silently dropped; the depth guard stops recursion.
	crate::Hook::Dispatch(Store, Name, "After")?;

	Ok(Rows.len())
}

/// Read every row of a table, decoded and sorted by key.
pub fn Read_Rows<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Key:impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let mut Out:Vec<T> = Vec::new();

	if let Ok(Table) = Read.open_table(At) {
		for Each in Table.iter().map_err(|Problem| format!("{Problem}"))? {
			let (RowKey, Bytes) =
				Each.map_err(|Problem| format!("{Problem}"))?;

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
	vec![
		crate::Error::Descriptor(),
		crate::Need::Descriptor(),
		crate::Terminal::Descriptor(),
		crate::Selection::Descriptor(),
		crate::Constraint::Descriptor(),
		crate::Capability::Descriptor(),
		crate::Composition::Descriptor(),
		crate::Route::Descriptor(),
		crate::Feature::Descriptor(),
		crate::StateFamily::Descriptor(),
		crate::Event::Descriptor(),
		crate::State::Descriptor(),
		crate::Delta::Descriptor(),
		crate::Position::Descriptor(),
		crate::Env::Descriptor(),
		crate::Require::Descriptor(),
		crate::Policy::Descriptor(),
		crate::Round::Descriptor(),
		crate::Reference::Descriptor(),
		crate::Extension::Descriptor(),
		crate::Workaround::Descriptor(),
		crate::ExtensionPoint::Descriptor(),
		crate::Keybinding::Descriptor(),
		crate::Menu::Descriptor(),
		crate::Boundary::Descriptor(),
		crate::Decision::Descriptor(),
		crate::Substitution::Descriptor(),
		crate::Port::Descriptor(),
		crate::Step::Descriptor(),
		crate::Tree::Descriptor(),
		crate::Adapter::Descriptor(),
		crate::Candidate::Descriptor(),
		crate::Tool::Descriptor(),
		crate::Session::Descriptor(),
		crate::Turn::Descriptor(),
		crate::FactKind::Descriptor(),
		crate::Mined::Descriptor(),
		crate::Host::Descriptor(),
		crate::HostEntry::Descriptor(),
		crate::Hook::Descriptor(),
		crate::Consumer::Descriptor(),
	]
}

/// Declare one record family: struct, key, defaults, validation, table
/// read/write, consistency check and its descriptor row.
#[macro_export]
macro_rules! Family {

	(
		$Name:ident,

		Schema: $Schema:literal,

		Table: $Table:ident,

		Title: $Title:literal,

		$(Projection: $Projection:literal,)?
		$(Keys: $Keys:ident,)?
		$(Append: $Append:literal,)?
		$(Scope_By: $Scope_By:ident,)?
		Fields { $( $(#[$Field_Meta:meta])* $Field:ident : $Ty:ty ),* $(,)? },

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
			$crate::Family::Write_Rows(
				Store,

				stringify!($Name),

				$crate::Table::$Table,

				Rows,

				|Each: &Type| Each.Key(),

				|Store: &std::path::Path, Each: &Type| Validate(Store, Each),

				None $(.or(Some(($Projection, SCHEMA))))?,

				false $(|| $Append)?,

				None $(.or(Some((|Each: &Type| Each.$Scope_By.clone()) as fn(&Type) -> String)))?,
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

			Id:&str,
		) -> Result<Option<String>, String> {
			for Each in Read(Store)? {
				if Each.Key() == Id {
					let Value = S!(Try(serde_json::to_value(&Each)))?;

					let mut Out =
						format!("{} {}", stringify!($Name), Each.Key());

					for Field in &[$( stringify!($Field) ),*] {
						let Text = match Value.get(*Field) {
							Some(serde_json::Value::String(Text)) => {
								Text.clone()
							},

							Some(serde_json::Value::Array(Items)) => Items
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

						Out.push_str(&format!(
							" {}={}",

							Field.to_lowercase(),

							Text
						));
					}

					return Ok(Some(Out));
				}
			}

			Ok(None)
		}

		pub fn Descriptor() -> $crate::Family::Descriptor {
			$crate::Family::Descriptor {
				Name: stringify!($Name),

				Schema: SCHEMA,

				Table: $crate::Table::$Table,

				Subject: concat!("Shared/Store::", stringify!($Name)),

				Reads: &[stringify!($Name)],

				Message: $Message,

				Title: $Title,

				Projection: None $(.or(Some($Projection)))?,

				Fields: &[$( stringify!($Field) ),*],

				Check: concat!(stringify!($Name), "_Consistent"),

				Count: |Store: &std::path::Path| Read(Store).map(|Rows| Rows.len()),

				Ids: |Store: &std::path::Path| {
					Read(Store).map(|Rows| Rows.into_iter().map(|Each| Each.Key()).collect())
				},

				Keys: {
					#[allow(unused_mut, unused_assignments)]
					let mut Mode = $crate::Family::Keys_Mode::Full;

					$( Mode = $crate::Family::Keys_Mode::$Keys; )?

					Mode
				},

				Rows: JSON_Rows,

				Eval: Eval,

				Consistent: Consistent,
			}
		}
	};
}

/// SHA-256 over `(key, bytes)` pairs sorted by key: the family's canonical
/// digest.
pub fn Digest_Rows(mut Rows:Vec<(String, Vec<u8>)>) -> String {
	use sha2::Digest as _;

	Rows.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Hasher = sha2::Sha256::new();

	for (Key, Bytes) in &Rows {
		Hasher.update(Key.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes);

		Hasher.update([b'\n']);
	}

	crate::Model::Hex(&Hasher.finalize())
}

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists).
pub fn Table_Digest(Store:&Path, Name:&str) -> Result<String, String> {
	let Families = All();

	let Some(One) = Families.iter().find(|Each| Each.Name == Name) else {
		return Err(format!("unknown family '{Name}'"));
	};

	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Table = Backplane::Recover! {
		Result: Read.open_table(One.Table),

		Miss: return Ok(String::new()),
	};

	let mut Rows:Vec<(String, Vec<u8>)> = Vec::new();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Rows.push((Key.value().to_string(), Value.value().to_vec()));
	}

	Ok(Digest_Rows(Rows))
}

/// The digest recorded for a family in `Metadata/<Family>/digest`, if any.
pub fn Stored_Digest(Store:&Path, Name:&str) -> Result<Option<String>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Meta = Backplane::Recover! {
		Result: Read.open_table(crate::Table::Metadata),

		Miss: return Ok(None),
	};

	let Key = format!("Metadata/{Name}/digest");

	let Found:Option<Vec<u8>> = match S!(Try(Meta.get(Key.as_str())))? {
		Some(Value) => Some(Value.value().to_vec()),

		None => None,
	};

	match Found {
		Some(Bytes) => {
			let Json:serde_json::Value =
				S!(Try(serde_json::from_slice(&Bytes)))?;

			Ok(S!(Json.get("Digest") |> Texted |> Map(|Each| Each.to_string())))
		},

		None => Ok(None),
	}
}

/// Recompute and record `Metadata/<Projection>/digest` for every non-empty
/// family, so a table written before its declaration carried a `Projection`
/// still gets its canonical digest.
pub fn Rehash(Store:&Path) -> Result<usize, String> {
	let Families = All();

	let mut Digests:Vec<(String, String)> = Vec::new();

	for One in &Families {
		let Some(Projection) = One.Projection else {
			continue;
		};

		let Rows = (One.Count)(Store).unwrap_or(0);

		if Rows == 0 {
			continue;
		}

		let Digest = Table_Digest(Store, One.Name)?;

		Digests.push((Projection.to_string(), Digest));
	}

	if Digests.is_empty() {
		return Ok(0);
	}

	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Meta = S!(Try(Write.open_table(crate::Table::Metadata)))?;

		for (Projection, Digest) in &Digests {
			let Bytes = S!(Try(serde_json::to_vec(
				&serde_json::json!({ "Digest": Digest })
			)))?;

			S!(Try(Meta.insert(
				format!("Metadata/{Projection}/digest").as_str(),
				Bytes.as_slice(),
			)))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Digests.len())
}
