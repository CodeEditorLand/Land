//! # LibraryStore::Inventory::S2::Address::Query::Rows: row adapters for the S2 query
//!
//! Router for the row-adapter children; each child owns its contract.

#[path = "ImplPath_Row_Shape.rs"]
pub mod ImplPath_Row_Shape;

#[path = "ImplPath_Row_Sequence.rs"]
pub mod ImplPath_Row_Sequence;

#[path = "ImplPath_Row_Flow.rs"]
pub mod ImplPath_Row_Flow;

#[path = "ImplLink_Row_Invocation.rs"]
pub mod ImplLink_Row_Invocation;
