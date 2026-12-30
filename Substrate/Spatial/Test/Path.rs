//! # Spatial::Test::Path: path normalisation, relative paths and slugs
//!
//! ## Contract
//!
//! - `Slash(<Text>)` MUST replace backslashes with `/` and leave forward
//!   slashes unchanged.
//! - `Relative(<Root>, <Path>)` MUST return the path relative to `<Root>` with
//!   `/` separators, or `None` when `<Path>` is not under `<Root>` (mechanism:
//!   `Option`).
//! - `Relative_Or(<Root>, <Path>)` MUST return the relative path when possible
//!   and the absolute path otherwise.
//! - `Strip_Suffix(<Text>, <Suffix>)` MUST remove only a trailing suffix.
//! - `Slug(<Text>, <Replaced>)` MUST replace each listed character with `_`.
//! - `Module(<Text>)` MUST replace `\` with `/` and drop leading `./`.
//! - `Normalize(<Text>)` MUST drop empty and `.` segments, pop on `..`
//!   (leading `..` is a no-op), and join with `/`.
//! - `Drive_End` and `Strip_Drive_Root` MUST recognise only `/X:` drive roots.
//! - `Native` MUST follow the compile target's separator and `Ignore_Case` MUST
//!   follow its case policy.
//! - `Fold_Case` MUST lowercase only on targets that ignore path case.
//!
//! ## Limits
//!
//! - Only Unix-style `/tmp/root` paths and the listed characters are tested;
//!   Windows drive roots and Unicode separators are not covered.
//! - No filesystem access or symlink resolution is performed.
//!
//! Because: stable relative paths and slugs are used as identifiers and
//! receipt keys.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Path/`; each leaf owns one
//! test.
#[path = "Path/Slash_Normalises_Separators.rs"]
pub mod Slash_Normalises_Separators;

#[path = "Path/Relative_Strips_Root_And_Falls_Back.rs"]
pub mod Relative_Strips_Root_And_Falls_Back;

#[path = "Path/Strip_Suffix_Removes_Only_A_Trailing_Suffix.rs"]
pub mod Strip_Suffix_Removes_Only_A_Trailing_Suffix;

#[path = "Path/Slug_Replaces_Listed_Characters.rs"]
pub mod Slug_Replaces_Listed_Characters;

#[path = "Path/Module_Normalises_Slashes_And_Leading_Dot.rs"]
pub mod Module_Normalises_Slashes_And_Leading_Dot;

#[path = "Path/Drive_Root_Is_Detected_And_Stripped_Without_Allocation.rs"]
pub mod Drive_Root_Is_Detected_And_Stripped_Without_Allocation;

#[path = "Path/Native_Uses_Compile_Target_Separator.rs"]
pub mod Native_Uses_Compile_Target_Separator;

#[path = "Path/Ignore_Case_Follows_Compile_Target.rs"]
pub mod Ignore_Case_Follows_Compile_Target;

#[path = "Path/Fold_Case_Follows_Compile_Target.rs"]
pub mod Fold_Case_Follows_Compile_Target;

#[path = "Path/Normalize_Collapses_Dot_Segments_And_Empty_Parts.rs"]
pub mod Normalize_Collapses_Dot_Segments_And_Empty_Parts;
