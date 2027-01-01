//! # Composite::Material::Material::Digest: Material::Digest

/// The material's stable digest over its text form.
pub fn Fn(
	Material: &super::Struct,
) -> crate::Foundation::Seal::Digest::SealDigest {
	crate::Foundation::Seal::Digest_Of::Fn(&super::Text::Fn(Material))
}
