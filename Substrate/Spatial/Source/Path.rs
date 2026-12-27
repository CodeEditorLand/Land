//! # Spatial::Path: slash-normalised path and segment helpers
//!
//! ## Contract
//!
//! - `Slash::Fn` MUST turn `\` into `/`.
//! - `Relative::Fn` MUST return the slash-normalised path under `Root`, or
//!   `None`; `Relative_Or::Fn` MUST fall back to the full slash-normalised
//!   path.
//! - `Strip_Suffix::Fn` MUST remove one trailing suffix when present.
//! - `Slug::Fn` MUST replace each listed character with `_`.
//! - `Module::Fn` MUST turn `\` into `/` and drop leading `./` segments.
//!
//! ## Limits
//!
//! - Pure path/string arithmetic; no I/O.

pub mod Relative;

pub mod Relative_Or;

pub mod Module;

pub mod Slash;

pub mod Slug;

pub mod Strip_Suffix;
