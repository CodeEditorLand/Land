//! # Hosted::Test::Behavior::Code: env-key prefix regression
//!
//! ## Contract
//!
//! - `EnvKey_Tries_Later_Prefixes_After_Invalid_Tail`: `Code::EnvKey::Fn` MUST
//!   try every prefix when an earlier prefix matches but its tail is invalid.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Code/EnvKey_Tries_Later_Prefixes_After_Invalid_Tail.rs"]
pub mod EnvKey_Tries_Later_Prefixes_After_Invalid_Tail;
