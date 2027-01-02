//! # Eliminate::Stage::TypeScript::Tests::Propagate: categorized workspace propagation test leaves
//!
//! Schema index: declares the test leaves under `Propagate/`; each leaf owns
//! one test.

#[path = "Propagate/RelativeCallerPromoted.rs"]
pub mod RelativeCallerPromoted;

#[path = "Propagate/PackageAliasCallerPromoted.rs"]
pub mod PackageAliasCallerPromoted;

#[path = "Propagate/TsconfigAliasCallerPromoted.rs"]
pub mod TsconfigAliasCallerPromoted;

#[path = "Propagate/ReexportCallerPromoted.rs"]
pub mod ReexportCallerPromoted;

#[path = "Propagate/TransitiveCallerPromoted.rs"]
pub mod TransitiveCallerPromoted;

#[path = "Propagate/BlockedCallerKept.rs"]
pub mod BlockedCallerKept;
