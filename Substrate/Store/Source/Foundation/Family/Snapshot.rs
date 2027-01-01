//! # LibraryStore::Foundation::Family::Snapshot: one read transaction for many family lookups
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Type, String>` MUST join the active write
//!   transaction, then an active read scope, before opening the store read-only
//!   once and holding one read transaction for every family table.
//! - `Digest(<Name>)` MUST compute the family's canonical table digest by
//!   streaming the table in key order, without materializing its rows.
//! - `Count(<Name>)` MUST answer redb's stored row count without decoding any
//!   row; `Keys(<Name>)` MUST return the stored keys in key order without
//!   decoding any value; `Stored_Digest(<Name>)` MUST read
//!   `Metadata/<Name>/digest`.
//! - `Read_Scope::Enter(<Store>)` MUST install one shared snapshot for every
//!   family read primitive until the guard drops, opening the store read-only
//!   at most once (never inside an active write transaction).
//! - `Rows(<Store>, <Table>)` MUST read one table's raw rows from the active
//!   write transaction or shared snapshot before opening the store read-only.
//! - An unknown family name MUST be refused; an absent family table MUST read
//!   as digest `""`, count `0` and no keys.
//!
//! ## Limits
//!
//! - One snapshot per read unit; drop it (or the read scope) before opening a
//!   write transaction.
//! - Shared snapshots are single-threaded (`Rc`); a read scope belongs to the
//!   thread that entered it.

/// A single-open read snapshot over every declared family table.
#[derive(Clone)]
pub struct FamilySnapshotType {
	Tables: Rc<
		BBTreeMap<
			String,
			TableDefinition<'static, &'static str, &'static [u8]>,
		>,
	>,

	Source: Source,
}

#[derive(Clone)]
enum Source {
	Read(Rc<Read_State>),

	Active,
}

struct Read_State {
	// Keeps the database's transaction tracker alive beside the read
	// transaction.
	_Database: redb::ReadOnlyDatabase,

	Read: redb::ReadTransaction,
}

/// Open the store read-only once and index every declared family table, or
/// join the active write transaction/read scope.
pub fn Fn(Store: &Path) -> Result<FamilySnapshotType, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Ok(FamilySnapshotType {
			Source: Source::Active,
			Tables: Tables(),
		});
	}

	if let Some(Shared) =
		Read_Active.with(|Cell| Cell.borrow().as_ref().cloned())
	{
		return Ok(Shared);
	}

	let Database = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Database
		.begin_read()
		.map_err(|Problem| format!("begin family snapshot read: {Problem}"))?;

	Ok(FamilySnapshotType {
		Source: Source::Read(Rc::new(Read_State { _Database: Database, Read })),

		Tables: Tables(),
	})
}

/// Enter a shared read scope: every family read primitive and `Snapshot::Fn`
/// joins this snapshot until the returned guard drops. Inside an active write
/// transaction every read already joins that transaction, so no read handle is
/// opened.
pub struct Read_Scope {
	Previous: Option<FamilySnapshotType>,

	Installed: bool,
}

impl Read_Scope {
	pub fn Enter(Store: &Path) -> Result<Read_Scope, String> {
		if Active.with(|Cell| Cell.borrow().is_some()) {
			return Ok(Read_Scope { Installed: false, Previous: None });
		}

		let Snapshot = Fn(Store)?;

		let Previous =
			Read_Active.with(|Cell| Cell.borrow_mut().replace(Snapshot));

		Ok(Read_Scope { Installed: true, Previous })
	}
}

impl Drop for Read_Scope {
	fn drop(&mut self) {
		if self.Installed {
			Read_Active.with(|Cell| {
				*Cell.borrow_mut() = self.Previous.take();
			});
		}
	}
}

fn Tables()
-> Rc<BBTreeMap<String, TableDefinition<'static, &'static str, &'static [u8]>>>
{
	let mut Tables = BBTreeMap::new();

	for One in All::Fn() {
		Tables.insert(One.Name(), One.Table);
	}

	Rc::new(Tables)
}

fn Shared_Read() -> Option<Rc<Read_State>> {
	Read_Active.with(|Cell| {
		Cell.borrow().as_ref().and_then(|Snapshot| {
			match &Snapshot.Source {
				Source::Read(State) => Some(Rc::clone(State)),

				Source::Active => None,
			}
		})
	})
}

/// Run `Work` with the shared read transaction when a read scope is active,
/// else with one freshly opened read-only database and transaction.
pub(super) fn With_Read<T>(
	Store: &Path,

	Work: impl FnOnce(&redb::ReadTransaction) -> Result<T, String>,
) -> Result<T, String> {
	if let Some(State) = Shared_Read() {
		return Work(&State.Read);
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	Work(&Read)
}

/// Every row of one table as `(key, bytes)`: from the active write
/// transaction when one is held, else from the shared/fresh read snapshot.
pub fn Rows(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,
) -> Result<Vec<(String, Vec<u8>)>, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Opened = match Write.open_table(At) {
				Ok(Opened) => Opened,

				Err(redb::TableError::TableDoesNotExist(_)) => {
					return Ok(Vec::new());
				},

				Err(Problem) => return Err(format!("{Problem}")),
			};

			let mut Out: Vec<(String, Vec<u8>)> =
				Vec::with_capacity(Opened.len().unwrap_or(0) as usize);

			for Each in S!(Try(Opened.iter()))? {
				let (Key, Bytes) = S!(Try(Each))?;

				Out.push((Key.value().to_string(), Bytes.value().to_vec()));
			}

			Ok(Out)
		});
	}

	With_Read(Store, |Read| Tabular::Storage::Row::Bytes::Fn(Read, At))
}

impl FamilySnapshotType {
	fn Table(
		&self,

		Name: &str,
	) -> Result<TableDefinition<'static, &'static str, &'static [u8]>, String>
	{
		self.Tables
			.get(Name)
			.copied()
			.ok_or_else(|| format!("unknown family '{Name}'"))
	}

	/// The canonical digest of one family's table (empty when the table is
	/// absent), computed in one streaming pass without copying rows.
	pub fn Digest(&self, Name: &str) -> Result<String, String> {
		let At = self.Table(Name)?;

		match &self.Source {
			Source::Read(State) => {
				match State.Read.open_table(At) {
					Ok(Table) => Table_Digest::From_Table(&Table),

					Err(redb::TableError::TableDoesNotExist(_)) => {
						Ok(String::new())
					},

					Err(Problem) => {
						Err(format!("open family table `{Name}`: {Problem}"))
					},
				}
			},

			Source::Active => {
				Active.with(|Cell| {
					let Borrow = Cell.borrow();

					let Some(Write) = Borrow.as_ref() else {
						return Err(String::from(
							"active transaction unavailable",
						));
					};

					match Write.open_table(At) {
						Ok(Table) => Table_Digest::From_Table(&Table),

						Err(redb::TableError::TableDoesNotExist(_)) => {
							Ok(String::new())
						},

						Err(Problem) => {
							Err(format!(
								"open family table `{Name}`: {Problem}"
							))
						},
					}
				})
			},
		}
	}

	/// How many rows one family table holds, without decoding a row.
	pub fn Count(&self, Name: &str) -> Result<usize, String> {
		let At = self.Table(Name)?;

		match &self.Source {
			Source::Read(State) => {
				match State.Read.open_table(At) {
					Ok(Table) => {
						Ok(Table.len().map_err(|Problem| {
							format!("count family table `{Name}`: {Problem}")
						})? as usize)
					},

					Err(redb::TableError::TableDoesNotExist(_)) => Ok(0),

					Err(Problem) => {
						Err(format!("open family table `{Name}`: {Problem}"))
					},
				}
			},

			Source::Active => {
				Active.with(|Cell| {
					let Borrow = Cell.borrow();

					let Some(Write) = Borrow.as_ref() else {
						return Err(String::from(
							"active transaction unavailable",
						));
					};

					match Write.open_table(At) {
						Ok(Table) => {
							Ok(Table.len().map_err(|Problem| {
								format!(
									"count family table `{Name}`: {Problem}"
								)
							})? as usize)
						},

						Err(redb::TableError::TableDoesNotExist(_)) => Ok(0),

						Err(Problem) => {
							Err(format!(
								"open family table `{Name}`: {Problem}"
							))
						},
					}
				})
			},
		}
	}

	/// Every stored key of one family table in key order, without decoding any
	/// row.
	pub fn Keys(&self, Name: &str) -> Result<Vec<String>, String> {
		let At = self.Table(Name)?;

		match &self.Source {
			Source::Read(State) => {
				let Table = match State.Read.open_table(At) {
					Ok(Table) => Table,

					Err(redb::TableError::TableDoesNotExist(_)) => {
						return Ok(Vec::new());
					},

					Err(Problem) => {
						return Err(format!(
							"open family table `{Name}`: {Problem}"
						));
					},
				};

				let mut Out: Vec<String> =
					Vec::with_capacity(Table.len().unwrap_or(0) as usize);

				for Each in Table.iter().map_err(|Problem| {
					format!("iterate family table `{Name}`: {Problem}")
				})? {
					let (Key, _) = Each.map_err(|Problem| {
						format!("read family table `{Name}`: {Problem}")
					})?;

					Out.push(Key.value().to_string());
				}

				Ok(Out)
			},

			Source::Active => {
				Active.with(|Cell| {
					let Borrow = Cell.borrow();

					let Some(Write) = Borrow.as_ref() else {
						return Err(String::from(
							"active transaction unavailable",
						));
					};

					let Table = match Write.open_table(At) {
						Ok(Table) => Table,

						Err(redb::TableError::TableDoesNotExist(_)) => {
							return Ok(Vec::new());
						},

						Err(Problem) => {
							return Err(format!(
								"open family table `{Name}`: {Problem}"
							));
						},
					};

					let mut Out: Vec<String> =
						Vec::with_capacity(Table.len().unwrap_or(0) as usize);

					for Each in Table.iter().map_err(|Problem| {
						format!("iterate family table `{Name}`: {Problem}")
					})? {
						let (Key, _) = Each.map_err(|Problem| {
							format!("read family table `{Name}`: {Problem}")
						})?;

						Out.push(Key.value().to_string());
					}

					Ok(Out)
				})
			},
		}
	}

	/// The digest recorded in `Metadata/<Name>/digest`, if any.
	pub fn Stored_Digest(&self, Name: &str) -> Result<Option<String>, String> {
		match &self.Source {
			Source::Read(State) => {
				let Meta = match State.Read.open_table(
					Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
				) {
					Ok(Meta) => Meta,

					Err(redb::TableError::TableDoesNotExist(_)) => {
						return Ok(None);
					},

					Err(Problem) => {
						return Err(format!("open Metadata table: {Problem}"));
					},
				};

				Stored_Digest::Of(&Meta, Name)
			},

			Source::Active => {
				Active.with(|Cell| {
					let Borrow = Cell.borrow();

					let Some(Write) = Borrow.as_ref() else {
						return Err(String::from(
							"active transaction unavailable",
						));
					};

					let Meta = match Write.open_table(
					Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
				) {
					Ok(Meta) => Meta,

					Err(redb::TableError::TableDoesNotExist(_)) => {
						return Ok(None);
					},

					Err(Problem) => {
						return Err(format!("open Metadata table: {Problem}"));
					},
				};

					Stored_Digest::Of(&Meta, Name)
				})
			},
		}
	}
}

use std::rc::Rc;

use bbtree::unsync::BBTreeMap;
use redb::ReadableTableMetadata;

use super::*;
