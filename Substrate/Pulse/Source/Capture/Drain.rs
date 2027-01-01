//! # Pulse::Capture::Drain: take every captured record
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Record::Entry::Struct>` MUST take every record captured in
//!   this process, oldest first, and leave the ring empty.
//!
//! ## Limits
//!
//! - A poisoned lock yields an empty vector.

/// Take every record captured in this process, oldest first.
pub fn Fn() -> Vec<crate::Record::Entry::Struct> {

	match crate::Plane::Fn::Fn().lock() {
		Ok(mut Each) => crate::Capture::Ring::Drain::Fn(&mut Each),

		Err(_) => Vec::new(),
	}
}
