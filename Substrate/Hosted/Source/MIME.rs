//! # Hosted::MIME: the canonical media-type table for HTTP content types
//!
//! ## Contract
//!
//! - `FromExtension::Fn(<Extension>) -> Option<&'static str>`: maps one file
//!   extension (with or without a leading `.`, any ASCII case) to its media
//!   type, with `; charset=utf-8` included for textual formats. Unknown or
//!   empty extensions return `None`.
//! - `FromExtension::Bare::Fn(<Extension>) -> Option<&'static str>`: the same
//!   lookup with `; parameter` suffixes removed, for callers that publish a
//!   parameter-free type (for example an indexing classifier).
//! - `FromPath::Fn(<Path>) -> Option<&'static str>`: maps the final extension
//!   of a filesystem path through `FromExtension`.
//! - `FromURL::Fn(<URL>) -> Option<&'static str>`: strips query and fragment,
//!   then maps the final path segment's extension through `FromExtension`.
//! - `Bare::Fn(<MediaType>) -> &'static str`: drops any `; parameter` suffix
//!   from a media type returned by this table.
//! - `Render::TypeScript::Fn() -> String`: pure renderer for the generated
//!   Common TypeScript bare extension lookup; Common Build writes the
//!   checked-in `TypeScript/Generated/MIME.ts` projection (never hand-edit).
//! - `MUST` be the single static table: adding or changing a row happens here,
//!   never in an Element (mechanism: `FromExtension::ROWS`).
//!
//! ## Limits
//!
//! - HTTP `Content-Type` only: source-language classification (for example
//!   `text/x-rust` for indexing) is a different policy and stays with the
//!   indexing owner. `FromExtension::Bare` supplies the shared HTTP spelling;
//!   an owner that deliberately differs keeps an explicit override row.
//! - A fixed table: unknown extensions are `None`, so each caller keeps its own
//!   fallback (`application/octet-stream`, `None`, ...).
//! - Pure lookup: no I/O, no allocation, no content sniffing.

pub mod Bare;

pub mod FromExtension;

pub mod FromPath;

pub mod FromURL;

pub mod Render;
