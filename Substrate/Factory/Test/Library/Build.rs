//! # Factory::Test::Library::Build: build emitter writes the output directory
//!
//! ## Contract
//!
//! - `Factory::Build::Expand::Fn` MUST expand an authored file into
//!   `Out/Factory/Library.rs` with the lexeme call removed.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Build/Build_Emitter_Writes_Out_Directory.rs"]
pub mod Build_Emitter_Writes_Out_Directory;
