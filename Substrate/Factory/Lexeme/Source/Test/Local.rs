//! # Lexeme::Test::Local: local `L!` wrapper and control-flow expansion
//!
//! ## Contract
//!
//! - A local `L!` block emits a `macro_rules! M` wrapper forwarding to
//!   `Lexeme::Local!`; a local lexeme expands control-flow shapes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Local_Block_Emits_Wrapper;

pub mod Local_Control_Flow_Expands;
