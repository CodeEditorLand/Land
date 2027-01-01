//! # Spatial::Query::Row::Link_Row: a row linking to a target id
//!
//! ## Contract
//!
//! - `RowLink_Row` MUST expose the `Target` id it links to.
//!
//! ## Limits
//!
//! - One accessor only.

/// One row linking to a target row by id.
pub trait RowLink_Row {

	fn Target(&self) -> &str;
}
