//! # Operational::Seal::Digest_Rows: digest rows
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> String` MUST delegate to
//!   `Kernel::Identity::DigestRows::Fn`.
//!
//! ## Limits
//!
//! - Pure delegation; no store reads.

pub fn Fn(Rows: Vec<(String, Vec<u8>)>) -> String {
	Kernel::Identity::DigestRows::Fn(Rows)
}
