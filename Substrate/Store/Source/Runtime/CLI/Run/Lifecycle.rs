//! # CLI::Run::Lifecycle: change the store's lifecycle or selection
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Mutation` groups the lifecycle writes: `Change`, `Land`, `Migrate`,
//!   `Normalise` and `Refresh`.
//! - `Support` groups the selection and helper verbs: `Defaults`, `Select`,
//!   `Store_Path`, `Unwrap` and `Usage`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lifecycle::<Child>`) remains valid.

pub mod Mutation;

pub mod Support;

pub use Mutation::*;

pub use Support::*;
