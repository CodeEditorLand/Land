//! # Hosted::ExtensionCompatibility::VSIX::Validate_Field: validate one VSIX manifest field into a typed refusal

/// Validate one VSIX manifest field, returning a typed refusal.
pub fn Fn(Field: &'static str, Value: &str) -> Result<(), Refusal> {
	if Is_Safe_Field(Value) {
		Ok(())
	} else {
		Err(Refusal::ManifestFieldInvalid { Field })
	}
}

use super::Is_Safe_Field::Fn as Is_Safe_Field;

use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
