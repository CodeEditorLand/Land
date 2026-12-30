//! # Tabular::Record::Descriptor: one record family's declaration
//!
//! ## Contract
//!
//! - `Descriptor` MUST describe one family: name, schema, table, subject,
//!   shard, reads, message, title, projection, visibility, event, fields,
//!   check, count, ids, key mode, rows, eval and consistent.
//! - `Key_Mode` MUST be `Full`, `Summary` or `None` and drive `Key::Collect`.
//!
//! ## Limits
//!
//! - Data only; `Family!` and the generic engine stay in
//!   `Store::Foundation::Family`.
//! - Functions take `&Path` and return rows/ids/checks; no second declaration.

pub mod Key_Mode;

/// One family's declaration: what it is, where it lives, and how to check it.
pub struct Struct {
	/// The family name (`Error`, `Terminal`, ...).
	pub Name:&'static str,

	/// The record schema id the family writes.
	pub Schema:&'static str,

	/// The table the rows live in.
	pub Table:TableDefinition<'static, &'static str, &'static [u8]>,

	/// The crate path the family belongs to
	/// (`Substrate/Store::Foundation::Error`).
	pub Subject:&'static str,

	/// The knowledge shard the family belongs to (its Store declaration
	/// domain, e.g. `Upstream`), carried into `Store::Shard` membership.
	pub Shard:&'static str,

	/// The tables this family's check reads.
	pub Reads:&'static [&'static str],

	/// What the family's consistent check asserts.
	pub Message:&'static str,

	/// The projection stem the family renders under (`Errors`).
	pub Title:&'static str,

	/// The projection name the family writes metadata under (`errors`), when
	/// declared.
	pub Projection:Option<&'static str>,

	/// `Public` (exposed to consumers and `Generated/`) or `Internal`
	/// (server-side only: keys, reductions, receipts, steps, plans).
	pub Visibility:&'static str,

	/// `true` for an event table: rows are visible inside the writing
	/// transaction (hooks and reducers see them) and cleared before commit.
	pub Event:bool,

	/// The field names in declaration order.
	pub Field:&'static [&'static str],

	/// The check id (`Error_Consistent`).
	pub Check:&'static str,

	/// Number of rows the family currently holds.
	pub Count:fn(&Path) -> Result<usize, String>,

	/// The keys the family contributes to `Key::Collect`.
	pub IDs:fn(&Path) -> Result<Vec<String>, String>,

	/// How the family contributes to `Key::Collect` (`Full` by default).
	pub Key_Mode:Key_Mode::Enum,

	/// The rows as JSON values, for the generic `Model::Family` renderer.
	pub Rows:fn(&Path) -> Result<Vec<serde_json::Value>, String>,

	/// One row formatted as `Family key field=value ...`, for `Eval`.
	pub Eval:fn(&Path, &str) -> Result<Option<String>, String>,

	/// Every row that fails validation, as `(subject, reason)`.
	pub Consistent:fn(&Path) -> Result<Vec<(String, String)>, String>,
}

use std::path::Path;

use redb::TableDefinition;
