//! # Factory::Test::Support: shared test fixtures
//!
//! ## Contract
//!
//! - Declares the shared fixture leaves used by the Factory test targets:
//!   whitespace compaction, token containment, single-source expansion, the
//!   provider double, the scratch root, hex validation and table shape rows.
//!
//! ## Limits
//!
//! - Tests only; no production code.
//!
//! Schema index: `Support` declares its child modules; each leaf owns one
//! fixture.

pub mod Compact;

pub mod Defaults;

pub mod Expand_Only;

pub mod Flags;

pub mod Has;

pub mod Hex64;

pub mod Parses;

pub mod ShapeRows;

pub mod TempRoot;
