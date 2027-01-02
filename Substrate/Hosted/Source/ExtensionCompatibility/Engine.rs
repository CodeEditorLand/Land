//! # Hosted::ExtensionCompatibility::Engine: VS Code `engines.vscode` range parsing and evaluation
//!
//! ## Contract
//!
//! - `Evaluate_Engine_Range_At::Fn(Range, ProductVersion, ProductDate) ->
//!   Compatibility`: evaluate one `engines.vscode` range against a product
//!   version/date, returning typed refusal reasons (`EngineRangeUnparseable`,
//!   `ProductVersionUnparseable`, `EngineRangeNotSpecific`, `EngineMismatch`).
//! - `Engine_Range_Allows_At::Fn` and `Engine_Range_Allows::Fn`: boolean forms
//!   mirroring VS Code's `isEngineValid` range semantics (`*`, caret, `>=`,
//!   wildcards, specificity, the `<1.0.0` rule and the
//!   `-YYYYMMDD[HH[MM]]` product-date suffix).
//! - `Evaluate_Engine_At::Fn(Engines, ProductVersion, ProductDate) ->
//!   Compatibility`, `Is_Engine_Compatible_At::Fn` and
//!   `Is_Engine_Compatible::Fn`: evaluate a manifest `engines` object; an empty
//!   product version or a missing `engines.vscode` is treated as compatible.
//! - `Parse` owns the private `Engine_Range` struct, `Parse_Engine_Range`,
//!   `Parse_Engine_NotBefore`, `Parse_Product_Date` and `Engine_Range_Matches`.
//!
//! ## Limits
//!
//! - The grammar accepts only the subset VS Code's validator accepts: `*`,
//!   `^x.y.z`, `>=x.y.z` and `x.y.z` with `x` wildcards.
//! - Pure value evaluation; no product version or date is read from disk.

pub mod Engine_Range_Allows;

pub mod Engine_Range_Allows_At;

pub mod Evaluate_Engine_At;

pub mod Evaluate_Engine_Range_At;

pub mod Is_Engine_Compatible;

pub mod Is_Engine_Compatible_At;

pub mod Parse;
