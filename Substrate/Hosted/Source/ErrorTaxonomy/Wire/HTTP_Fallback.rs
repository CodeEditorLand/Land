//! # Hosted::ErrorTaxonomy::Wire::HTTP_Fallback: canonical code for an HTTP status code

/// Canonical code for an HTTP status code (unknown -> catch-all).
pub fn Fn(Status: u16) -> &'static str {
	match Status {
		400 | 405 | 413 | 415 | 422 => "common.argument.invalid",

		401 | 403 => "common.access.denied",

		404 => "common.filesystem.not-found",

		408 | 504 => "common.transport.timeout",

		409 => "common.filesystem.already-exists",

		429 | 502 | 503 => "common.transport.unavailable",

		499 => "common.transport.cancelled",

		501 => "common.feature.not-implemented",

		500 => "common.internal.unknown",

		_ => UnknownCode::Const,
	}
}

use super::super::Lookup::UnknownCode;
