//! # LibraryStore::Inventory::S2::Address::Query: subtree queries over the S2 rows
//!
//! ## Contract
//!
//! - `Shapes_In`, `Sequences_In`, `Flows_In` and `Invocations_In` MUST filter
//!   S2 rows to cells inside the query cell (`S2::Family::Cell::Contains`); `*_In_Text`
//!   MUST derive the query cell from a path.
//! - A row whose cell key does not parse MUST be excluded; a query cell with no
//!   rows MUST return an empty result, not an error.
//!
//! ## Limits
//!
//! - A cell prefix is a subtree; the same filter is the semantics a redb range
//!   scan will use.
//! - Query only; validation reports malformed cells.
//!
//! ## Categories
//!
//! - `Rows` groups the row adapters: `ImplPath_Row_Shape`,
//!   `ImplPath_Row_Sequence`, `ImplPath_Row_Flow` and
//!   `ImplLink_Row_Invocation`.
//! - `Filters` groups the subtree filters: `Shapes_In`, `Shapes_In_Path`,
//!   `Sequences_In`, `Flows_In`, `Invocations_In`, `Cells_In` and
//!   `Cells_In_Path`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Query::<Child>`) remains valid.

#[path = "Query/Rows.rs"]
pub mod Rows;

#[path = "Query/Filters.rs"]
pub mod Filters;

pub use Rows::*;

pub use Filters::*;
