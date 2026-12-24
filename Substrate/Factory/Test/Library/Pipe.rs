//! # Factory::Test::Library::Pipe: pipe and `Then` chain forms
//!
//! ## Contract
//!
//! - Both `|>` and `Then` chains MUST expand to the same method chain as the
//!   equivalent named shape call.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Pipe/Pipe_Form_Expands.rs"]
pub mod Pipe_Form_Expands;

#[path = "Pipe/Then_Pipe_Form_Expands.rs"]
pub mod Then_Pipe_Form_Expands;
