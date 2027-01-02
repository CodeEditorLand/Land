//! # Hosted::MIME::Render: pure renderer for the generated Common TypeScript MIME lookup
//!
//! ## Contract
//!
//! - `TypeScript::Fn() -> String`: renders the Common TypeScript bare MIME
//!   lookup (`MIME_BARE_ROWS` + `BareMIMEOf`) from
//!   `FromExtension::ROWS` in canonical row order.
//! - Pure function of the canonical table: no I/O, clock, or second row list;
//!   Common Build owns writing `Element/Common/TypeScript/Generated/MIME.ts`.
//!
//! ## Limits
//!
//! - Render-only: full media types with charset parameters and path/URL
//!   parsing stay with the Hosted Rust owners and callers; callers keep their
//!   own unknown-extension fallback (`application/octet-stream`, `None`, ...).

pub mod TypeScript;
