//! # Constructive::Emit::Verify::Verify_Claims: refuse while a claim waits

/// Refuse when the store still waits for another Element's artefact.
pub fn Fn(Knowledge: &Path) -> Result<(), String> {
	if !Knowledge.is_file() {
		return Ok(());
	}

	let Claims = Store::Workflow::Claim::Read::Fn(Knowledge, "Mountain")?;

	let Needs: Vec<Store::Runtime::Poll::Need::PollNeed> = Claims
		.iter()
		.map(|Each| {
			Store::Runtime::Poll::Need::PollNeed {
				From: Each.From.as_str(),

				Kind: Each.Kind.as_str(),

				Variant: Each.Variant.as_str(),
			}
		})
		.collect();

	let Readiness = Store::Runtime::Poll::Fn(Knowledge, &Needs)?;

	B!(Guard(
		Readiness.Ready,
		format!("Mountain waits for: {}", Readiness.Waiting.join(", "))
	));

	Ok(())
}

use std::path::Path;
