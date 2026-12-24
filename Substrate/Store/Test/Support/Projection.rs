//! # LibraryStore::Test::Support::Projection: Projection test helpers
//!
//! ## Contract
//!
//! - Schema index: declares the helper fixtures of the Projection targets.

#[path = "Projection/Column.rs"]
pub mod Column;

#[path = "Projection/Consumer.rs"]
pub mod Consumer;

#[path = "Projection/Index.rs"]
pub mod Index;

#[path = "Projection/Listener.rs"]
pub mod Listener;

#[path = "Projection/Rule.rs"]
pub mod Rule;

#[path = "Projection/View.rs"]
pub mod View;
