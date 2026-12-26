//! # Telemetry::Runtime::Transport::Status: whether an HTTP status line reports success
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> bool`: true only for an `HTTP/<version> <code>` status line
//!   whose three-digit code is in the 2xx range.
//!
//! ## Limits
//!
//! - Reads the status line alone; headers and body are not inspected.

/// Whether an HTTP status line reports a successful (2xx) response.
pub(super) fn Fn(Line:&str) -> bool {
	let mut Parts = Line.split_whitespace();

	let Version = Parts.next().unwrap_or("");

	if !Version.starts_with("HTTP/") {
		return false;
	}

	let Code = Parts.next().unwrap_or("");

	if Code.len() != 3 || !Code.bytes().all(|Each| Each.is_ascii_digit()) {
		return false;
	}

	match Code.parse::<u16>() {
		Ok(Value) => (200..=299).contains(&Value),

		Err(_) => false,
	}
}
