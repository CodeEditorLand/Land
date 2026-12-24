//! # CLI::Run::Lifecycle::Support: the selection and helper verbs: defaults, select, store path, unwrap and usage
//!
//! Router for the support children; each child owns its contract.

#[path = "Defaults.rs"]
pub mod Defaults;

#[path = "Select.rs"]
pub mod Select;

#[path = "Store_Path.rs"]
pub mod Store_Path;

#[path = "Unwrap.rs"]
pub mod Unwrap;

#[path = "Usage.rs"]
pub mod Usage;
