//! # Rail::Tests: the attribute helpers' own suite
//!
//! ## Contract
//!
//! - One leaf per check pins the flag mapping, path refusals, nested attribute
//!   reading, and nested rewrite.
//!
//! ## Limits
//!
//! - Tests only; no production code.

mod Flag_From_Path_Accepts_Capability_Path;

mod Flag_From_Path_Refuses_Bad_Paths;

mod Nested_Attribute_Reads_When_And_Unless;

mod Nested_Attribute_Refuses_Non_Literal_And_Raw_Flag;

mod Rewrite_Propagates_Nested_Refusals;

mod Rewrite_Replaces_Nested_Attributes_And_Keeps_Others;
