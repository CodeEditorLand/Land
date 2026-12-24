//! # Spatial::Test::Cell: S2 key, hierarchy, range, path and cover algebra
//!
//! ## Contract
//!
//! - `Key`/`Parse_Key` MUST round-trip canonical 16-hex keys and refuse bad
//!   lengths/non-hex text.
//! - `Level`/`Face`/`Parent`/`Child`/`Contains`/`Range` MUST implement the u64
//!   S2 layout, including refusal at level 30 and invalid zero ids.
//! - `Hash`/`Cell_Of_Hash`/`Key_Of`/`Cell_Of_Path`/`Key_Of_Path` MUST be
//!   deterministic and make each path prefix an ancestor.
//! - `Token`/`Cover`/`Path_Cells`/`Validate_Path`/`Validate_Region` MUST
//!   normalise, split and validate keys.
//!
//! ## Limits
//!
//! - Fixed keys and paths only; no exhaustive S2 geometry or Hilbert ordering.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Cell/`; each leaf owns one
//! test.

#[path = "Cell/Address.rs"]
pub mod Address;

#[path = "Cell/Tree.rs"]
pub mod Tree;

#[path = "Cell/Support.rs"]
pub mod Support;
