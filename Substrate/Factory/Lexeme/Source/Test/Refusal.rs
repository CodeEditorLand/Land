//! # Lexeme::Test::Refusal: unknown shapes, wrong arity and unknown pipe atoms
//!
//! ## Contract
//!
//! - Unknown shapes, wrong argument counts and unknown pipe atoms MUST be
//!   refused with the name or expected count.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod An_Unknown_Atom_In_A_Pipe_Is_Refused;

pub mod An_Unknown_Shape_Is_Refused_By_Name;

pub mod A_Wrong_Argument_Count_Is_Refused;
