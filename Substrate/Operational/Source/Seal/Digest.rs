//! # Operational::Seal::Digest: join parts with `|` and hash
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> String` MUST join `<Parts>` with `|` and hash through
//!   `Kernel::Identity::DigestParts::Fn`.
//!
//! ## Limits
//!
//! - Pure delegation; no store reads.

pub fn Fn(Parts: &[&str]) -> String { Kernel::Identity::DigestParts::Fn(Parts) }
