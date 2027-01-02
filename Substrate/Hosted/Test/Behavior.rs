//! # Hosted::Test::Behavior: regression gates for reviewed edge cases
//!
//! ## Contract
//!
//! - `Code::EnvKey::Fn` MUST try every prefix when an earlier prefix matches
//!   but its tail is invalid.
//! - `ExtHostRPC::Split` MUST refuse a method segment containing `/`.
//! - `Text::Splice` MUST refuse edits whose boundaries split a UTF-8 character.
//! - `Text::Splice` MUST refuse equal zero-length spans at one offset while
//!   still allowing adjacent edits.
//! - `Markdown::Table::Format::Fn` MUST close an element whose only child is
//!   whitespace-only text.
//! - `Markdown::Table::Row` and `Markdown::Table::Rule` MUST not panic when
//!   fewer widths than cells/alignments are supplied.
//! - `File::Reads::Canonical::Fn` MUST drop a Windows `\\?\` verbatim disk prefix and
//!   MUST still fall back to the original path when canonicalisation fails.
//! - `File::Reads::Canonical::Fn` MUST keep a Windows verbatim prefix on a reserved
//!   multi-dot device name (`CON.tar.gz`).
//! - `Stdio::{Stdout, Stderr, Flush, Warn}` and the best-effort write macros
//!   MUST return normally on open streams and MUST NOT panic when the inherited
//!   stream is a closed pipe.
//! - `File::Writes::WriteAtomic::Fn` MUST create missing parents, replace an existing
//!   target, leave no temporary sibling behind and report a blocked parent as
//!   an error naming the path.
//! - `File::Writes::WriteChanged::Fn` MUST replace a differing target atomically,
//!   report `false` and leave an identical target untouched (mtime preserved),
//!   and leave no temporary sibling behind.
//! - `File::Writes::Clear::Fn` MUST remove a stale tree, recreate the directory empty
//!   and treat a missing directory as already clear.
//! - `URL::From_Path` MUST render a canonical `file:///` URL and `URL::Scheme`
//!   MUST fold an upper-case scheme while refusing a drive.
//! - `URL::Build_Reference` MUST emit `//` only for a non-empty authority or
//!   the `file` scheme.
//! - `Platform` constants MUST follow the compile target: OS/architecture
//!   names, host predicates, `PATH` separator and executable suffix.
//! - `Time` readings MUST convert timestamps to epoch units and saturate at `0`
//!   before the epoch.
//! - `Workspace::Excludes` MUST match excluded paths at a path boundary only.
//! - `Workspace::{Parse, Read, Exclude_List, Excludes_Path, Relative_Path,
//!   Element_Directories}` MUST derive exclusions from the root `Cargo.toml`
//!   `[workspace] exclude` list and skip excluded Element directories.
//!
//! ## Limits
//!
//! - Focused regression cases only; broader module behavior is covered by the
//!   per-module test files.
//!
//! Schema index: declares the category modules `Code`, `ExtHostRPC`, `File`,
//! `Markdown`, `Stdio`, `Text`, `URL`, `Platform`, `Time` and `Workspace`,
//! and the shared `Support` fixture; each leaf owns one test.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "Behavior/Code.rs"]
pub mod Code;

#[path = "Behavior/ExtHostRPC.rs"]
pub mod ExtHostRPC;

#[path = "Behavior/File.rs"]
pub mod File;

#[path = "Behavior/Markdown.rs"]
pub mod Markdown;

#[path = "Behavior/Stdio.rs"]
pub mod Stdio;

#[path = "Behavior/Text.rs"]
pub mod Text;

#[path = "Behavior/URL.rs"]
pub mod URL;

#[path = "Behavior/Platform.rs"]
pub mod Platform;

#[path = "Behavior/Time.rs"]
pub mod Time;

#[path = "Behavior/Workspace.rs"]
pub mod Workspace;

mod Support;
