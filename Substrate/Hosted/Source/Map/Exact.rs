//! # Hosted::Map::Exact: rows whose `match` is `exact`
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> impl Iterator<Item = &Value>`: yields only rows whose
//!   `match` kind is `exact` (through `Match::Fn`).
//! - `MUST` keep the row order (mechanism: `filter` over the slice iterator).
//!
//! ## Limits
//!
//! - Borrows the rows; the iterator cannot outlive them.

use serde_json::Value;

/// Rows whose `match` is `exact`.
pub fn Fn<'a>(Rows:&'a [Value]) -> impl Iterator<Item = &'a Value> + 'a {

	Rows.iter().filter(|Row| super::Match::Fn(*Row) == "exact")
}
