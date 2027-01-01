//! # Hosted::HTML: HTML prose escaping and structured elements
//!
//! ## Contract
//!
//! - `Escape::Fn(<Text>) -> String`: `<` becomes `&lt;`; an `&` that starts an
//!   entity reference (`&#<digits>;` or `&<alphanumeric>;`) becomes `&amp;`,
//!   otherwise it stays `&`.
//! - `Tag::Fn(<Tag>, <Attrs>, <Children>) -> String`: renders one element with
//!   ordered attributes and raw child markup.
//! - `Attr::Fn(<Name>, <Value>) -> Attribute::HTMLAttribute`: an attribute whose value
//!   is escaped through `Escape::HTML`.
//! - `RawAttr::Fn(<Name>, <Value>) -> Attribute::HTMLAttribute`: an attribute whose
//!   value is already safe markup.
//! - `Class::Fn(<Value>) -> Attribute::HTMLAttribute`: a raw `class` attribute.
//! - `Text::Fn(<Text>) -> String`: escaped text content through `Escape::HTML`.
//! - `Raw::Fn(<Text>) -> String`: trusted markup content.
//! - `Fragment::Fn(<Children>) -> String`: concatenates child markup in order.
//!
//! ## Limits
//!
//! - `Escape` covers only what Markdown prose needs: `<` and entity-leading
//!   `&`; other HTML syntax is left to the caller.
//! - Elements always close explicitly; no markup parsing or validation is
//!   performed.
//!
//! ## Categories
//!
//! - `Elements` groups `Attribute`, `Attr`, `Class`, `RawAttr`, `Tag`, `Raw`,
//!   `Fragment` and `Text`.
//! - `Escaping` groups `Escape` and the private `EntityAt` helper.
//!
//! Both categories are public and re-exported at this root, so every original
//! public path (`HTML::<Child>`) remains valid.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Elements;

pub mod Escaping;

pub use Elements::*;

pub use Escaping::*;
