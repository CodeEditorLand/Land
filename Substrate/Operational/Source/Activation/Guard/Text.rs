//! # Operational::Activation::Guard::Text: the guard's text form
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String` MUST return the guard's single-line text form.
//!
//! ## Limits
//!
//! - `Name:Allow`.

/// The guard's single-line text form.
pub fn Fn(Guard:&super::Struct) -> String {

	format!("{}:{}", Guard.Body.Name, Guard.Body.Allow)
}
