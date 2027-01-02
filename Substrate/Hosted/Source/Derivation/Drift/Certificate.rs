//! # Hosted::Derivation::Drift::Certificate: committed-certificate verification and pass-outcome caching
//!
//! ## Contract
//!
//! - `Verify_Certificate::Fn` and `Verify_Certificate_With::Fn`: parse the
//!   committed `Land.Certificate/1` artifact, run `Hosted::Certificate::{Verify,
//!   Fresh::With, Verify_Authority}` and compare canonical bytes rendered through
//!   `Hosted::Provenance::Emit::JSON` with the fresh engine certificate;
//!   mismatches are `CertificateDrift`, structural/freshness/authority problems
//!   are `CertificateProblem`.
//! - `Certificate_Outcome_Cache::Trait`: caller-supplied pass-outcome cache
//!   (`Probe`, `Record`); the shared verification ledger
//!   (`Validate::Incremental` in Maintain) implements it.
//! - `Certificate_Verification_Identity::Fn`: semantic identity over committed
//!   certificate content, fresh emitted bytes, current input/output section
//!   roots and the authority/policy vocabulary, using the persistent
//!   stamp-validated file-digest and parsed-certificate owners.
//! - `Verify_Certificate_Cached::Fn`: cache-probe/record wrapper over
//!   `Verify_Certificate_With`, recording only zero-finding passes.
//!
//! ## Limits
//!
//! - Read-only; never writes certificates or stores and never owns a cache.

pub mod Certificate_Outcome_Cache;

pub mod Certificate_Verification_Identity;

pub mod Persistent_File_Digest;

pub mod Verify_Certificate;

pub mod Verify_Certificate_Cached;

pub mod Verify_Certificate_With;
