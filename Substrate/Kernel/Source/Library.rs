//! # Kernel: the common library below every substrate
//!
//! ## Contract
//!
//! - `Identity`: digests (`Digest_Of`, `Digest`, `Verify`), canonical text
//!   (`Canonical`) and the validation checks (`Require`, `One_Of`, `Sealed`).
//! - `Fix`: the bounded fixed-point driver (`Fix`, `Fix_Error`).
//! - Every substrate MAY depend on `Kernel`; `Kernel` MUST NOT depend on a
//!   substrate, a product, a store or an Element.
//! - `Kernel` MUST stay free of I/O, redb, Tauri, syn/OXC and proc-macro
//!   tokens; primitives only.
//!
//! ## Limits
//!
//! - Declaration file: `Identity` and `Fix` own the behaviour and their
//!   refusals; `Shape`/`Position`/`Container`/`Lens` and `Refusal` are not yet
//!   extracted.
//! - No product, store, Element or author names; no runtime services.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod Fix;
pub mod Identity;
