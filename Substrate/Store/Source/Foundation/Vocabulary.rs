//! # LibraryStore::Foundation::Vocabulary: the identifiers and markers the products share
//!
//! ## Contract
//!
//! - One barrel hierarchy rooted at this module MUST hold the string
//!   identifiers crossing product boundaries: mechanism ids/planes, Rest
//!   rewrite markers, `MountainIPCInvoke` method names, `performance.mark`
//!   names.
//! - Each constant MUST live in its own leaf module (the module path carries
//!   the identifier; the leaf declares one nameless `Const`) and MUST state
//!   what the string names and which products use it; one constant per
//!   identifier.
//! - A value without an owner comment, a second spelling, or a TypeScript
//!   literal disagreeing with these constants MUST be refused.
//!
//! ## Limits
//!
//! - Rename is one edit; modules reference the leaf constant, not the literal.
//! - Programs are authored against these names; drift is a rename in both
//!   places.
//!
//! ## Who reads this tree
//!
//! - `Store`: `Mechanism` rows and `Surface` ids use `Mechanism`/`Plane`.
//! - `Rest`: `Rewrite::Shapes::Program`, `Rewrite::Resource::Loader`,
//!   `Rewrite::Resource::Worker` and `Rewrite::Resource::OutputFolder` use
//!   `Marker`; the TS programs under `Configuration/Source/Rewrite/Program`
//!   author the same mark and method names.
//! - `Mountain`: the IPC dispatcher and diagnostics read `IPC` method names.
//! - `Maintain`: inventory projections key on `Mechanism` ids.

#[path = "Vocabulary/Mechanism.rs"]
pub mod Mechanism;

#[path = "Vocabulary/Plane.rs"]
pub mod Plane;

#[path = "Vocabulary/Marker.rs"]
pub mod Marker;

#[path = "Vocabulary/IPC.rs"]
pub mod IPC;

#[path = "Vocabulary/Status.rs"]
pub mod Status;

#[path = "Vocabulary/Collector.rs"]
pub mod Collector;

#[path = "Vocabulary/Provider.rs"]
pub mod Provider;
