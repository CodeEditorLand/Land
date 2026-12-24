//! # LibraryStore::Projection::Model: the read-side shape declarations: columns, filters, indexes and views
//!
//! Router for the model children; each child owns its contract.

#[path = "Column.rs"]
pub mod Column;

#[path = "Filter.rs"]
pub mod Filter;

#[path = "Index.rs"]
pub mod Index;

#[path = "View.rs"]
pub mod View;
