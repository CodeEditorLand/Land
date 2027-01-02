//! # LibraryStore::Workflow::Procedure::Plan: derive a procedure plan from the port's hooks: one `Pending` step per hook in port order, excluding the terminal `retire`

/// Derive a procedure plan from the port's hooks: one `Pending` step per hook
/// in port order, excluding the terminal `retire`.
///
/// ## Why this exists
///
/// The port declares the procedure's hooks; the plan turns them into the step
/// rows the procedure will run, each carrying a digest over its profile, input
/// and hook so a changed profile or input changes the step identity. Deriving
/// the plan from the port keeps the step list and the hook list from drifting.
///
/// ## What it refuses
///
/// - An empty profile: refused, a plan needs a profile.
/// - A port with no hooks left after excluding `retire`: refused, naming the
///   port.
pub fn Fn(
	Port: &crate::Workflow::Port::Type,

	Profile: &str,

	Input: &str,
) -> Result<Vec<crate::Workflow::Step::Type>, String> {
	if Profile.is_empty() {
		return Err(String::from("a procedure plan needs a profile"));
	}

	let Steps: Vec<crate::Workflow::Step::Type> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.map(|Hook| {
			crate::Workflow::Step::Type {
				Command: String::new(),

				Digest: Operational::Seal::Digest::Fn(&[Profile, Input, Hook]),

				Gate: String::new(),

				ID: format!("{}/{}", Port.ID, Hook),

				Input: Input.to_string(),

				Outcome: String::from("Pending"),

				Procedure: Port.ID.clone(),

				Profile: Profile.to_string(),

				Receipt: String::new(),
			}
		})
		.collect();

	if Steps.is_empty() {
		return Err(format!("port `{}` declares no steps", Port.ID));
	}

	Ok(Steps)
}

use super::*;
