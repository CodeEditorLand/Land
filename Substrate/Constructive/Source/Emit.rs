//! # Constructive::Emit: generated build artifacts from the knowledge store
//!
//! ## Contract
//!
//! - Store-backed emitters MUST cover cfg flags, command registry, route
//!   registration, terminal registry, Sky/Pages notice check and
//!   protocol-authority comparison; each MUST take the directive record and
//!   store path; none reads a hardcoded project path.
//! - A missing store MUST emit nothing for registry/cfg and refuse the notice
//!   check naming the missing artefact; a store that exists without an `Active`
//!   selection row (unseeded/empty) MUST fall back to compiled-in defaults (no
//!   cfg flags, empty route registration) with a warning rather than failing
//!   the build; a malformed cfg directive MUST fail before recording.
//!
//! ## Limits
//!
//! - One implementation per Element build script; no Store orchestration in the
//!   script.
//! - No hardcoded project path.


pub mod Cfg;

pub mod Settle;

pub mod Verify;
