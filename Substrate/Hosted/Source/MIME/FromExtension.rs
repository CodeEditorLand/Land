//! # Hosted::MIME::FromExtension: the static extension-to-media-type table
//!
//! ## Contract
//!
//! - `ROWS: &[(&str, &str)]`: every canonical extension and its media type.
//!   This is the one table; `FromPath` and `FromURL` read it through `Fn`.
//! - `Fn(<Extension>) -> Option<&'static str>`: accepts an extension with or
//!   without a leading `.`, compares ASCII case-insensitively without
//!   allocating, and returns `None` for an empty or unknown extension.
//! - `Bare::Fn(<Extension>) -> Option<&'static str>`: the same lookup followed
//!   by `super::super::Bare::Fn`, so the result carries no parameters.
//!
//! ## Limits
//!
//! - Textual formats carry `; charset=utf-8`; callers that need the bare type
//!   pass the result through `super::Bare::Fn`.
//! - Linear scan over a small static table: no runtime map is built.

/// Every canonical extension row: `(extension without dot, media type)`.
pub const ROWS: &[(&str, &str)] = &[
	("cjs", "application/javascript; charset=utf-8"),
	("css", "text/css; charset=utf-8"),
	("eot", "application/vnd.ms-fontobject"),
	("gif", "image/gif"),
	("htm", "text/html; charset=utf-8"),
	("html", "text/html; charset=utf-8"),
	("ico", "image/x-icon"),
	("jpeg", "image/jpeg"),
	("jpg", "image/jpeg"),
	("js", "application/javascript; charset=utf-8"),
	("json", "application/json; charset=utf-8"),
	("map", "application/json; charset=utf-8"),
	("md", "text/markdown; charset=utf-8"),
	("mjs", "application/javascript; charset=utf-8"),
	("otf", "font/otf"),
	("png", "image/png"),
	("svg", "image/svg+xml"),
	("ttf", "font/ttf"),
	("txt", "text/plain; charset=utf-8"),
	("wasm", "application/wasm"),
	("webmanifest", "application/manifest+json; charset=utf-8"),
	("webp", "image/webp"),
	("woff", "font/woff"),
	("woff2", "font/woff2"),
	("xml", "application/xml"),
];

pub mod Bare;

/// Media type for one extension, or `None` when the table has no row.
pub fn Fn(Extension: &str) -> Option<&'static str> {
	let Extension = Extension.strip_prefix('.').unwrap_or(Extension);

	if Extension.is_empty() {
		return None;
	}

	ROWS.iter().find_map(|(Key, Value)| {
		Key.eq_ignore_ascii_case(Extension).then_some(*Value)
	})
}
