//! # Lexical::Pipeline: compile `L!` blocks into a table and expand calls
//!
//! ## Contract
//!
//! - `Compile::Fn::Fn` MUST lex one Rust source string, find every `L!` call
//!   and compile its token tree into a `Pipeline::Table::PipelineTable`
//!   Container row.
//! - `Table::From_Block::Fn` MUST build atom/shape rows, refuse duplicate
//!   names and forbidden panic tokens; `Table::Reference::Fn` MUST render the
//!   how-to.
//! - `Expand::Fn::Fn` MUST expand `Name(Arg, ...)` and `Expr |> Atom |> ...`
//!   calls, applying atoms first and shapes second.
//!
//! ## Limits
//!
//! - One token-stream reader; no parser, lossless syntax tree or I/O.

pub mod Compile;

pub mod Expand;

pub mod Table;
