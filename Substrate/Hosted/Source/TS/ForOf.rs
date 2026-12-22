//! # Hosted::TS::ForOf: renders for (const <Left> of <Iterable>) <Body>
//!
//! ## Contract
//!
//! - `Fn(<Left>, <Iterable>, <Body>) -> String`: renders `for (const <Left> of
//!   <Iterable>) <Body>`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `for (const <Left> of <Iterable>) <Body>`.
pub fn Fn(Left:&str, Iterable:&str, Body:&str) -> String {

	format!("for (const {Left} of {Iterable}) {Body}")
}
