//! # Constructive::Requirement::Declaration::Spec: one declared build requirement
//!
//! ## Contract
//!
//! - `Struct` carries the id, subject, predicate, expected statement and gate
//!   of one build invariant.

/// One requirement of the build system, declared with its gate.
pub struct Struct {

	pub ID:&'static str,

	pub Subject:&'static str,

	pub Predicate:&'static str,

	pub Expected:&'static str,

	pub Gate:&'static str,
}
