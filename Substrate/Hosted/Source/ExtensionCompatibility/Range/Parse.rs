//! # Hosted::ExtensionCompatibility::Range::Parse: internal npm-range parser vocabulary and helpers
//!
//! ## Contract
//!
//! - `Range_Version::Struct` and `Prim::Enum`: the private parsed
//!   three-component version and primitive comparison rows.
//! - `Parse_Range_Host::Fn`, `Range_Components::Fn`, `Range_Check::Fn`,
//!   `Range_Split_Op::Fn`, `Range_Expand::Fn` and `Range_Alternative::Fn`:
//!   parse one host version, one component list, one operator token and one
//!   range alternative, and expand operators (`^`, `~`, `>=`, `>`, `<=`, `<`,
//!   `=`, `==` and hyphen ranges) into `Prim` rows.
//!
//! ## Limits
//!
//! - Internal to `Range`; `Range_Version` and `Prim` are not public outside the
//!   range module.

pub mod Parse_Range_Host;

pub mod Prim;

pub mod Range_Alternative;

pub mod Range_Check;

pub mod Range_Components;

pub mod Range_Expand;

pub mod Range_Split_Op;

pub mod Range_Version;
