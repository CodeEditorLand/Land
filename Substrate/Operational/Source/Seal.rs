//! # Operational::Seal: the shared validation and sealing helpers
//!
//! ## Contract
//!
//! - `Digest::Fn(<Parts>) -> <Digest>`: join `<Parts>` with `|` and hash
//!   through `Kernel::Identity::DigestParts::Fn`; `Digest_Rows::Fn` delegates
//!   to `Kernel::Identity::DigestRows::Fn`.
//! - `Require::Fn`, `One_Of::Fn` and `Sealed::Fn` MUST delegate to
//!   `Kernel::Identity` and refuse with the named subject/id/field.
//!
//! ## Limits
//!
//! - Pure validation/sealing only; no store reads.
//! - `Known` row lookup stays in `Store::Foundation::Seal`.

pub mod Digest;

pub mod Digest_Rows;

pub mod One_Of;

pub mod Require;

pub mod Sealed;
