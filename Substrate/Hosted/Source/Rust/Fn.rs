//! # Hosted::Rust::Fn: a function or method with its body
//!
//! ## Contract
//!
//! - `Fn(<Signature>, <Body>) -> String`: `<Signature> <Body>`.
//! - `MUST` separate signature and body with one space (mechanism:
//!   `format!`).
//!
//! ## Limits
//!
//! - Does not validate the signature or body; no escaping.

/// Renders one function or method with its body.
pub fn Fn(Signature:&str, Body:&str) -> String { format!("{Signature} {Body}") }
