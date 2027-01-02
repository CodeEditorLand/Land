//! # Hosted::ErrorTaxonomy::Wire::gRPC_Fallback: canonical code for a numeric gRPC status code

/// Canonical code for a numeric gRPC status code (unknown -> catch-all).
pub fn Fn(Status: u32) -> &'static str {
	match Status {
		1 | 10 => "common.transport.cancelled",

		2 => "common.internal.unknown",

		3 | 11 => "common.argument.invalid",

		4 => "common.transport.timeout",

		5 => "common.filesystem.not-found",

		6 => "common.filesystem.already-exists",

		7 => "common.filesystem.permission-denied",

		8 | 14 => "common.transport.unavailable",

		9 => "common.feature.unavailable",

		12 => "common.feature.not-implemented",

		13 => "common.internal.unknown",

		15 => "common.serialization.failed",

		16 => "common.access.denied",

		_ => UnknownCode::Const,
	}
}

use super::super::Lookup::UnknownCode;
