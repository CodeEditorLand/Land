//! # Factory::Test::Support::Flags: a provider with one flag, one failing key and one watched path
//!
//! ## Contract
//!
//! - `SupportFlags`: a provider with `enabled` resolving to `true`, `boom` failing
//!   with `boom: provider offline`, and `Feature.txt` watched.

pub mod ImplProvider;

/// Provider with one flag, one failing key and one watched path.
pub struct SupportFlags;
