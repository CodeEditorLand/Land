//! # Factory::Test::Expand::Global: shared lexicon caching and compilation
//!
//! ## Contract
//!
//! - `Global::Load::Fn` caches per thread, `Global::Compile::Fn` is uncached
//!   and deterministic, and `Global::Clear::Fn` drops the cached table.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Global/Global_Fn_Caches_And_Compiles_The_Shared_Lexicon.rs"]
pub mod Global_Fn_Caches_And_Compiles_The_Shared_Lexicon;
