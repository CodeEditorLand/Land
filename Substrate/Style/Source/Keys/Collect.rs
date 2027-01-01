//! # Style::Keys::Collect: collect the sortable containers from a script
//!
//! ## Contract
//!
//! - `Language::Fn` maps a path to a script source type.
//! - `Literal_Key::Fn` extracts the key text of a string literal token.
//! - `Script_Collector::CollectScript_Collector` walks object literals whose properties are all
//!   static.
//! - `Transform_TypeScript::Fn` sorts one script source.
//!
//! ## Limits
//!
//! - The collector reads the OXC AST only; no hand scan.

pub mod Language;

pub mod Literal_Key;

pub mod Script_Collector;

pub mod Transform_TypeScript;
