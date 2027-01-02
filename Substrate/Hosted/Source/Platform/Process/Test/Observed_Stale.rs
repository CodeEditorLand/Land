//! # Hosted::Platform::Process::Test::Observed_Stale: build the shared stale-owner observation fixture

/// Observed stale-owner fixture for a 2023-era `node.exe` process.
pub(super) fn Fn() -> Observed {
	Observed {
		PID: 4242,

		Image: Some(String::from(r"C:\Program Files\nodejs\node.exe")),

		Command_Line: Some(String::from(
			"\"C:\\Program Files\\nodejs\\node.exe\" \"C:\\Land\\bootstrap-cocoon.js\"",
		)),

		Created_At: Some(500_000),
	}
}

use crate::Platform::Process::Verify::Observed::Struct as Observed;
