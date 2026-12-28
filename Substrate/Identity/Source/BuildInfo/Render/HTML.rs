//! # Identity::BuildInfo::Render::HTML: render the HTML meta projection
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: two `<meta>` tags (`land-build-info` with
//!   every field, `land-product-version` with the version) ready to embed in a
//!   document head; attribute values are HTML-escaped.
//! - Deterministic: the same record yields identical text.

/// Render the HTML meta projection.
pub fn Fn(Info:&Struct) -> String {

	let Features = Info.Features.join(",");

	format!(
		"<meta name=\"land-build-info\" content=\"product={};version={};channel={};commit={};buildDate={};buildKind={};platform={};features={}\" />\n<meta name=\"land-product-version\" content=\"{}\" />\n",

		Escape(&Info.Product),

		Escape(&Info.Version),

		Escape(&Info.Channel),

		Escape(&Info.Commit),

		Escape(&Info.Build_Date),

		Escape(&Info.Build_Kind),

		Escape(&Info.Platform),

		Escape(&Features),

		Escape(&Info.Version),
	)
}

fn Escape(Value:&str) -> String {

	Value
		.replace('&', "&amp;")
		.replace('"', "&quot;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
}

use super::super::Model::Struct;
