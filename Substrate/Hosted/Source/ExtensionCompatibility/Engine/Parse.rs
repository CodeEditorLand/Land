//! # Hosted::ExtensionCompatibility::Engine::Parse: internal engine-range parser vocabulary and helpers
//!
//! ## Contract
//!
//! - `Engine_Range::Struct`: one parsed `engines.vscode` range (the subset VS
//!   Code's validator accepts: `*`, `^x.y.z`, `>=x.y.z`, `x.y.z` with `x`
//!   wildcards and the `-YYYYMMDD[HH[MM]]` product-date suffix).
//! - `Parse_Engine_Range::Fn`, `Parse_Engine_NotBefore::Fn` and
//!   `Parse_Product_Date::Fn`: parse one engine range, its product-date suffix
//!   and one product date.
//! - `Engine_Range_Matches::Fn`: whether a product version/date matches one
//!   parsed engine range.
//!
//! ## Limits
//!
//! - Internal to `Engine`; `Engine_Range` is not public outside the engine
//!   module.

pub mod Engine_Range;

pub mod Engine_Range_Matches;

pub mod Parse_Engine_NotBefore;

pub mod Parse_Engine_Range;

pub mod Parse_Product_Date;
