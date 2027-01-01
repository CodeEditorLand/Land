//! # Identity::Render: the same identity, said the way a consumer reads it
//!
//! ## Contract
//!
//! - `Fn(Projection::RenderProjection, &super::Struct, &super::Digest::IdentityDigest) -> String`:
//!   renders one projection over a closed set: minimal address, version string,
//!   qualified build address, filesystem name, or JSON envelope.
//! - `MUST` render the minimal, version, qualified and filesystem forms with
//!   the first twelve hexadecimal characters of the build key, and `JSON` with
//!   the full key.
//! - `MUST` embed the record under the `Declared` profile in `JSON`.
//! - `MUST NOT` parse a rendered string back into an identity, or include a
//!   local path or date.
//!
//! ## Limits
//!
//! - Does not validate the caller-supplied `Address` axes or the `Identity`
//!   fields; it formats them as given.
//! - The filesystem form is not a positional grammar; it joins parts with
//!   hyphens and is never split on them.
//! - No projection invents a date or a local path.
//!
//! Implementation detail: `Width` and `Short::Fn` are used by `Fn` alone.
//!
//! Cohesive mechanism: `Fn` and its `Address` and `Projection` children define
//! the one projection surface.

pub mod Address;

pub mod Projection;

mod Short;

mod Width;

/// Render one projection of one identity.
///
/// `Build` supplies the key; `Minimal`, `Version`, `Qualified` and `Filesystem`
/// show its first twelve characters, while `JSON` carries the full key.
pub fn Fn(
	Projection: Projection::RenderProjection,

	Identity: &super::IdentityIdentity,

	Build: &super::Digest::IdentityDigest,
) -> String {

	let Key = Short::Fn(Build);

	match Projection {
		Projection::RenderProjection::Minimal => {
			format!("{}/{Key}", Identity.Product)
		},

		Projection::RenderProjection::Version => {
			format!("{}+Build.{Key}", Identity.Version)
		},

		Projection::RenderProjection::JSON => {
			format!(
				"{{\"Identity\":{},\"Build\":\"{}\"}}",

				super::Canonical::Fn::Fn(
					super::Profile::IdentityProfile::Declared,

					Identity
				),

				Build.Text()
			)
		},

		Projection::RenderProjection::Qualified(Each) => {
			format!(
				"{}/{}/{}/{}/{}/{}/{}/{Key}",

				Identity.Product,

				Each.Form,

				Each.Edition,

				Each.Evaluation,

				Identity.Version,

				Each.Target,

				Each.ArtifactRole
			)
		},

		Projection::RenderProjection::Filesystem(Each) => {
			format!(
				"{}-{}-{}-{}-{}-{}-{}-{Key}",

				Identity.Product,

				Each.Form,

				Each.Edition,

				Each.Evaluation,

				Identity.Version,

				Each.Target,

				Each.ArtifactRole
			)
		},
	}
}
