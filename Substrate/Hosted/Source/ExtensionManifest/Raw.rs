//! # Hosted::ExtensionManifest::Raw: raw package.json value readers shared by the manifest stages
//!
//! ## Contract
//!
//! - `Text::Fn(Value, Key)`: the non-empty string field, else `None`.
//! - `Strings::Fn(Value, Key)`: the sorted, deduplicated string-array field.
//! - `OptionalStrings::Fn(Value, Key)`: an explicit string array preserving
//!   declaration order and presence; absent or non-array fields yield `None`.
//! - `OptionalValue::Fn(Value, Key)`: a non-null field value copied verbatim.
//! - `StringsOf::Fn(Option<&Value>)`: a string array read from an
//!   already-decoded normalized value.
//! - `Array::Fn(Value, Key)`: the array field slice, or an empty slice.
//! - `Runnable::Fn(Manifest)`: whether the manifest has a runnable entry
//!   (`main` or `browser`).
//! - `Event_Strings::Fn(Contributes, Section, Field, Prefix)`:
//!   `<Prefix><Field>` for every array entry of `Section` whose field is a
//!   non-empty string.
//! - `Entry_ID::Fn(Entry)`: the primary identifier of one contributes entry
//!   value.
//!
//! ## Limits
//!
//! - Read-only value projections; no validation, ordering or fallback policy
//!   beyond the documented defaults.

pub mod Array;

pub mod Entry_ID;

pub mod Event_Strings;

pub mod OptionalStrings;

pub mod OptionalValue;

pub mod Runnable;

pub mod Strings;

pub mod StringsOf;

pub mod Text;
