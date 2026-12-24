//! # Kernel::Test::Support::Algebra: fold and unfold fixtures
//!
//! ## Contract
//!
//! - `Count`: an `Algebra<Shape, usize>` that folds a shape to its count.
//! - `Arity`: a `Coalgebra<Shape, usize>` that unfolds a count to its shape.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Arity;

pub mod Count;
