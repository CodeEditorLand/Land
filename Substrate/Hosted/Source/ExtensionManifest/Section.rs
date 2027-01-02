//! # Hosted::ExtensionManifest::Section: typed contributes section counts, entries and validation
//!
//! ## Contract
//!
//! - `Section_Count::Fn(Value) -> usize`: number of declared units in one
//!   contributes section value (array length, object key count or 1), the same
//!   measure the `Sections` counts carry.
//! - `Section_Entries::Fn(Section, Value, &mut Vec<SectionEntryRow>)`: one
//!   contributes section value projected into typed section entry rows; arrays
//!   yield one row per element, object-grouped sections one row per group key
//!   and scalar sections one row, so the row count always equals
//!   `Section_Count::Fn(Value)`.
//! - `Validate_Sections::Fn(ID, &[SectionRow], &[SectionEntryRow]) ->
//!   Result<(), String>`: every contributes section key must belong to the
//!   closed classification, every section entry needs its declared section row
//!   and the per-section entry count must equal the declared count; unknown
//!   sections fail instead of vanishing from coverage.
//!
//! ## Limits
//!
//! - Validation never drops rows; the Rest fact gate calls
//!   `Validate_Sections::Fn` so the fact fails explicitly.

pub mod Section_Count;

pub mod Section_Entries;

pub mod Validate_Sections;
