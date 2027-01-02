//! # Hosted::ExtensionCompatibility::Test: extension compatibility unit tests
//!
//! ## Contract
//!
//! - Declares test categories mirroring the source domains: `Dependency`,
//!   `Engine`, `Proposal`, `Range`, `Resolver`, `TargetPlatform`, `VSIX` and
//!   `Version`.
//! - One leaf per original unit test, each named `Fn`; test bodies and
//!   assertions are unchanged.
//!
//! ## Limits
//!
//! - Pure value evaluation; no file system, network or `product.json` access.

mod Dependency;

mod Engine;

mod Proposal;

mod Range;

mod Resolver;

mod TargetPlatform;

mod VSIX;

mod Version;
