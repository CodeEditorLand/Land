//! # Composite::Seal: deterministic sealing, digests and canonical text
//!
//! ## Contract
//!
//! - `Digest_Of(<Text>) -> <Digest>`: SHA-256 of UTF-8 text as 64 lowercase hex
//!   chars; `Canonical(<Text>)`: tabs, newlines and carriage returns become
//!   spaces; `Verify(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) ==
//!   <Digest>`.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity`; no second hash implementation.

pub mod Digest;

pub mod Digest_Of;

pub mod Canonical;

pub mod Verify;
