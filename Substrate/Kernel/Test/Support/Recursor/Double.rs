//! # Kernel::Test::Support::Recursor::Double: double a fact
//!
//! ## Contract
//!
//! - `RecursorDouble`: a recursor that returns `Fact * 2`.

pub mod ImplRecursor;

/// A recursor that doubles its fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecursorDouble;
