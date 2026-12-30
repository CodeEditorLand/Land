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
//! - `Normalize::Fn` MUST drop empty and `.` segments, pop on `..` (leading
//!   `..` on an empty stack is a no-op), and join the remaining segments with
//!   `/`.
//! - `Drive_End::Fn` MUST locate a leading `/X:` URI drive root;
//!   `Strip_Drive_Root::Fn` MUST drop its leading `/`.
//! - `Native::Fn` MUST convert `/` to the compile target's native separator and
//!   borrow the input unchanged on targets that already use `/`.
//! - `Ignore_Case::Const` MUST be the one compile-time path case policy:
//!   `false` on Linux, `true` everywhere else.
//! - `Fold_Case::Fn` MUST fold a path text with Unicode lowercasing on targets
//!   that ignore path case and borrow it unchanged on Linux.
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

pub mod Drive_End;

pub mod Strip_Drive_Root;

pub mod Native;

pub mod Ignore_Case;

pub mod Fold_Case;

pub mod Normalize;
