//! # Hosted::Derivation::Drift::Artifact::Verify_Text: compare already-read committed text with fresh text

/// Compare already-read committed text with fresh text: `None` when equal,
/// `Some(Finding)` (`Kind::StaleOutput`) when the committed bytes are stale.
/// Callers that hold committed text instead of a path (for example a producer
/// check that receives the committed artifact from its caller) use this one
/// comparison instead of spelling their own stale message.
pub fn Fn(
	Subject: &str,

	Committed: &str,

	Fresh: &str,

	Regen: &str,
) -> Option<Finding> {
	if Committed == Fresh {
		return None;
	}

	Some(Finding::New(
		Kind::StaleOutput,
		Subject,
		format!(
			"artifact {Subject} is stale ({} committed bytes, {} fresh \
			 bytes); regenerate with: {Regen}",
			Committed.len(),
			Fresh.len()
		),
		Regen,
	))
}

use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
