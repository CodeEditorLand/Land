//! # Composite::Structure::Proposal::Proposal::Check: Proposal::Check

/// Check the proposal's shape and digest.
pub fn Fn(Proposal: &super::Struct) -> Result<(), String> {
	super::Check_Shape::Fn(&Proposal.Body)?;

	if Proposal.Body.Digest
		!= crate::Foundation::Seal::Digest_Of::Fn(&super::Text::Fn(Proposal))
	{
		return Err(format!(
			"proposal `{}` digest does not match its text",
			Proposal.Body.ID
		));
	}

	Ok(())
}
