//! # Hosted::Environment::Toolchain::Diagnostic: typed toolchain probe diagnostics
//!
//! ## Contract
//!
//! - `Diagnostic`: stable `Code`, `Severity`, `Tool` and one rendered
//!   `Message`.
//! - Codes: `EXECUTABLE_MISSING`, `PROBE_FAILED`, `VERSION_MISMATCH` and
//!   `OVERRIDE_INVALID`.
//! - `Render`: one stable line `severity: code: tool: message`.
//!
//! ## Limits
//!
//! - Pure records; the caller decides where to log or print them.

/// The tool executable was neither overridden nor found on `PATH`.
pub const EXECUTABLE_MISSING: &str = "toolchain.executable.missing";

/// The executable exists but its capability probe failed or printed no version.
pub const PROBE_FAILED: &str = "toolchain.probe.failed";

/// The observed tool version does not satisfy the required version.
pub const VERSION_MISMATCH: &str = "toolchain.version.mismatch";

/// An override variable names a path that does not hold the tool.
pub const OVERRIDE_INVALID: &str = "toolchain.override.invalid";

/// One typed toolchain diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
	/// Stable diagnostic code.
	pub Code: &'static str,

	/// Diagnostic severity.
	pub Severity: Severity,

	/// The tool the diagnostic describes.
	pub Tool: Tool,

	/// Human-readable detail.
	pub Message: String,
}

impl Diagnostic {
	/// Render one stable line.
	pub fn Render(&self) -> String {
		format!(
			"{}: {}: {}: {}",
			self.Severity.As_Str(),
			self.Code,
			self.Tool.As_Str(),
			self.Message
		)
	}
}

/// The missing-executable diagnostic.
pub fn Missing(
	Tool: Tool,

	Program: &str,

	Overrides: &[&'static str],
) -> Diagnostic {
	let Override_Text = match Overrides.is_empty() {
		true => String::from("no environment override is registered"),

		false => format!("overrides: {}", Overrides.join(", ")),
	};

	Diagnostic {
		Code: EXECUTABLE_MISSING,

		Severity: Severity::Error,

		Tool,

		Message: format!("`{Program}` was not found on PATH; {Override_Text}"),
	}
}

/// The failed-probe diagnostic.
pub fn Probe_Failed(Tool: Tool, Program: &str, Detail: &str) -> Diagnostic {
	Diagnostic {
		Code: PROBE_FAILED,

		Severity: Severity::Error,

		Tool,

		Message: format!("`{Program}` capability probe failed: {Detail}"),
	}
}

/// The version-mismatch diagnostic.
pub fn Version_Mismatch(
	Tool: Tool,

	Observed: &str,

	Required: Requirement,
) -> Diagnostic {
	Diagnostic {
		Code: VERSION_MISMATCH,

		Severity: Severity::Error,

		Tool,

		Message: format!(
			"observed `{Observed}` does not satisfy required `{}`",
			Required.Text()
		),
	}
}

/// The invalid-override diagnostic.
pub fn Override_Invalid(Tool: Tool, Name: &str, Value: &str) -> Diagnostic {
	Diagnostic {
		Code: OVERRIDE_INVALID,

		Severity: Severity::Warn,

		Tool,

		Message: format!("{Name}=`{Value}` does not name an existing tool"),
	}
}

use super::{Requirement::Requirement, Tool::Tool};
use crate::Diagnostic::Severity;
