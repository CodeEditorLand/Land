//! # Operational::Context: the invocation context a reducer runs under
//!
//! ## Contract
//!
//! - `Type::OperationalContextRow` `{ Sender, Timestamp, Connection, Auth,
//!   Database, Seed }` MUST describe the caller, time, connection, auth, store
//!   identity and RNG seed.
//! - `With::Fn(Context, Work)` MUST make one context current for `Work` and
//!   restore the previous one; `Current::Fn()` MUST return it or `Anonymous`
//!   outside any `With`.
//! - `Random::Fn()` MUST draw from the deterministic `SplitMix` over `Seed +
//!   Draw`, never external entropy; `Random_At::Fn(Seed, Draw)` MUST be the
//!   pure step.
//! - `For_Lifecycle::Fn(Which, Owner, Connection)` MUST give the
//!   sender/connection rules for `Init`, `Upgrade`, `Connected`,
//!   `Disconnected`, `Scheduled`.
//!
//! ## Limits
//!
//! - The context is descriptive; a consumer requiring a sender refuses an empty
//!   `Sender` itself.
//! - Thread-local only; no signature change on every reducer.

pub mod Current;

pub mod Database;

pub mod For_Lifecycle;

mod Support;

pub mod Random;

pub mod Random_At;

pub mod Type;

pub mod With;
