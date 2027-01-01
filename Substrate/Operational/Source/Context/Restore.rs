//! # Operational::Context::Restore: restore the previous context on drop
//!
//! ## Contract
//!
//! - `ContextRestore` MUST restore the previous context and draw counter when
//!   the scope ends, even while unwinding from a panic.
//!
//! ## Limits
//!
//! - A drop guard only.

#[path = "Restore/Drop.rs"]
pub mod Drop;

pub(in crate::Context) struct ContextRestore {
	pub(in crate::Context) Previous:
		Option<super::super::Type::OperationalContextRow>,

	pub(in crate::Context) Draws: u64,
}
