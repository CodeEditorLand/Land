//! # LibraryStore::Test::Support::Runtime::Junction: Junction fixtures
//!
//! ## Contract
//!
//! - Schema index: declares `Init`, `Need`, `Realize` and `Silent`.

#[path = "Junction/Init.rs"]
pub mod Init;

#[path = "Junction/Realize.rs"]
pub mod Realize;

#[path = "Junction/Silent.rs"]
pub mod Silent;
