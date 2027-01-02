//! # Hosted::ExtensionCompatibility::Resolver: the one typed resolver entry point
//!
//! ## Contract
//!
//! - `Request::Struct` (with the `Default` method leaf): the typed request for
//!   one extension compatibility decision: product version and build date, host
//!   and extension target platforms, granted/requested API proposals, installed
//!   extensions, built-in and engine/dependency evaluation flags; `Default`
//!   uses the host target platform.
//! - `Resolve::Fn(&Manifest, &Request) -> Compatibility`: evaluates the engine
//!   (unless the manifest is a built-in or declarative and the engine is not
//!   required), the target platform, requested API proposals and required
//!   extension dependencies, combining every refusal.
//! - `Parse_And_Resolve::Fn(Directory, &Value, &Request) -> (Manifest,
//!   Compatibility)`: parses through the one shared
//!   `Hosted::ExtensionManifest::Parse::Fn` owner first and resolves the
//!   result.
//!
//! ## Limits
//!
//! - Pure value evaluation; no consumer re-reads `package.json` or invents its
//!   own compatibility rule.

pub mod Parse_And_Resolve;

pub mod Request;

pub mod Resolve;
