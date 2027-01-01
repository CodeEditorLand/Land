//! # LibraryStore::Build::Check::Run::Procedure::Procedure_Hooks: every procedure hook has a handler and every handler is a hook
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: for each procedure port
//!   reports `Every_Export_Hook_Has_A_Handler`,
//!   `Every_Infer_Hook_Has_A_Handler` or `Every_Substitute_Hook_Has_A_Handler`
//!   for a non-retire hook without a handler or a handler that is not a hook.
//!
//! ## Limits
//!
//! - The handler lists are the runner's declared lists in `Procedure`.

/// Every procedure hook has a handler and every handler is a hook.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every non-retire hook of each declared procedure port has a handler in
	// its runner's handler list, and no handler names a hook the port does
	// not declare.
	{
		for (Port_ID, Handlers, Check) in {
			let Eliminated:[(&str, &[&str], &str); 3] = [
				(
					"Procedure/Export",

					crate::Workflow::Procedure::Export_Handlers::Const,

					"Every_Export_Hook_Has_A_Handler",
				),

				(
					"Procedure/Infer",

					crate::Workflow::Procedure::Infer_Handlers::Const,

					"Every_Infer_Hook_Has_A_Handler",
				),

				(
					"Procedure/Substitute",

					crate::Workflow::Procedure::Substitute_Handlers::Const,

					"Every_Substitute_Hook_Has_A_Handler",
				),
			];

			Eliminated
		} {
			let Port = crate::Workflow::Port::Defaults()
				.into_iter()
				.find(|Each| Each.ID == Port_ID);

			match Port {
				Some(Port) => {
					for Hook in &Port.Hooks {
						if Hook.as_str() == "retire" {
							continue;
						}

						if !Handlers.contains(&Hook.as_str()) {
							Out.push(One(
								Check,

								Hook,

								"Error",

								&format!(
									"hook `{Hook}` of `{Port_ID}` has no \
									 handler in the runner's handler list"
								),
							));
						}
					}

					for Handler in Handlers {
						if !Port
							.Hooks
							.iter()
							.any(|Hook| Hook.as_str() == *Handler)

						{
							Out.push(One(
								Check,

								Handler,

								"Error",

								&format!(
									"handler `{Handler}` is not a hook of \
									 `{Port_ID}`"
								),
							));
						}
					}
				},

				None => {
					Out.push(One(
						Check,

						Port_ID,

						"Error",

						&format!("`{Port_ID}` port is not declared"),
					));
				},
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::{Diagnostic::CheckDiagnostic as Diagnostic, One::Fn as One};
