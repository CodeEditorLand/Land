//! # Lexical::Pipeline::Expand: expand one call or pipe
//!
//! ## Contract
//!
//! - `T!` MUST accept `Name(Arg, ...)` and `Expr |> Atom |> Atom(Arg, ...)`; a
//!   pipe MUST apply atoms first and shapes second left to right.
//! - An input with no pipe separator or shape call, an unknown shape/atom, or
//!   wrong argument count MUST be refused naming the shape/step/expected count.
//!
//! ## Limits
//!
//! - Token grammar only, independent of `syn`.
//! - `|>` is not a Rust operator; pipe steps may be bare atoms.
//! - Trailing tokens after a pipe.

pub mod Call;

pub mod Call_Form;

pub mod Fn;

pub mod Parse_Steps;

pub mod Pipe;

pub mod Split_Pipe;

pub mod Step;
