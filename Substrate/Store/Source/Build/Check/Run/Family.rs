//! # LibraryStore::Build::Check::Run::Family: store-family and reducer-graph checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Schema` groups the check-table, family-declaration and schema checks:
//!   `Check_Consistent`, `Every_Family_Has_A_Digest`,
//!   `Every_Family_Has_A_Reference`, `Every_Family_Is_Converted`,
//!   `Every_Schema_Has_A_Major`, `Family_Consistent` and
//!   `Schema_Migration_Safe`.
//! - `Reducers` groups the connection and reducer-graph checks: `Connection`,
//!   `Every_Reducer_Has_A_Dispatcher`, `Every_Reducer_Is_Isolated`,
//!   `Reducer_Acyclic` and `Reducer_Consistent`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Family::<Child>`) remains valid.

pub mod Reducers;

pub mod Schema;

pub use Reducers::*;

pub use Schema::*;
