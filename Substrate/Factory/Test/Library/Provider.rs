//! # Factory::Test::Library::Provider: provider bind resolution and refusal
//!
//! ## Contract
//!
//! - A provider `Bind("enabled")` MUST resolve to `true` at expansion time and
//!   a missing key MUST be refused by key.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Provider/Missing_Provider_Bind_Refuses_By_Key.rs"]
pub mod Missing_Provider_Bind_Refuses_By_Key;

#[path = "Provider/Provider_Bind_Resolves_At_Build_Time.rs"]
pub mod Provider_Bind_Resolves_At_Build_Time;
