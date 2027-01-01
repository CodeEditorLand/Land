//! # Identity::Configuration::Read::Variable: one stated variable
//!
//! ## Contract
//!
//! - `Fn(<Stated>, <Name>) -> Error::Result::ErrorResultType<String>`: one
//!   variable the caller states, or the refusal that says it did not.
//!
//! ## Limits
//!
//! - Private to `Configuration::Read`.

/// One variable the caller states, or the refusal that says it did not.
pub(super) fn Fn(
	Stated: &[(String, Option<String>)],

	Name: &str,
) -> super::super::super::Error::Result::ErrorResultType<String> {
	match Stated.iter().find(|Each| Each.0 == Name) {
		Some((_, Some(Each))) => Ok(Each.clone()),

		Some((_, None)) => {
			Err(super::super::super::Error::IdentityErrorEnum::Refused(
				format!("{Name} is not stated by the caller"),
			))
		},

		None => {
			Err(super::super::super::Error::IdentityErrorEnum::Refused(
				format!(
					"the inventory does not declare {Name}, so the configuration \
				 cannot be named"
				),
			))
		},
	}
}
