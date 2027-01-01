//! # Kernel::Refusal::New: build one refusal
//!
//! ## Contract
//!
//! - `Struct::New(<Kind>, <Detail>) -> Struct`: builds one refusal, keeping
//!   both unchanged.
//!
//! ## Limits
//!
//! - Does not refuse an empty detail.

impl KernelRefusal {
	/// Build one refusal.
	pub fn New(
		Kind: super::Kind::RefusalKindEnum,

		Detail: impl Into<String>,
	) -> Self {
		Self { Detail: Detail.into(), Kind }
	}
}

use super::KernelRefusal;
