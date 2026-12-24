//! # Kernel::Test::Support::Lens: person and field lens fixtures
//!
//! ## Contract
//!
//! - `Person`: a two-field record; `NameLens` and `AgeLens` are the field
//!   lenses over it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AgeLens;

pub mod NameLens;

pub mod Person;
