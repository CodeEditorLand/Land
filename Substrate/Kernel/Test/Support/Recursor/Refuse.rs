//! # Kernel::Test::Support::Recursor::Refuse: refuse a fact
//!
//! ## Contract
//!
//! - `RecursorRefuse`: a recursor that returns `Err("refused <Fact>")`.

pub mod ImplRecursor;

/// A recursor that refuses its fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecursorRefuse;
