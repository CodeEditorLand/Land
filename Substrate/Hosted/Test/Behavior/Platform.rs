//! # Hosted::Test::Behavior::Platform: compile-time platform primitives
//!
//! ## Contract
//!
//! - `Constants_Follow_The_Compile_Target`: OS/architecture names equal the
//!   Rust target constants; predicates, `PATH` separator and executable suffix
//!   follow the target OS.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Platform/Constants_Follow_The_Compile_Target.rs"]
pub mod Constants_Follow_The_Compile_Target;
