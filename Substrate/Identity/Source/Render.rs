//! # Identity::Render: the same identity, said the way a consumer reads it
//!
//! ## Contract
//!
//! - `Fn(Projection::Enum, &super::Struct, &super::Digest::Type) -> String`:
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
//! Implementation detail: `Width` and `Short` are used by `Fn` alone.
//!
//! Cohesive mechanism: `Fn` and its `Address` and `Projection` children define
//! the one projection surface.

pub mod Address;

pub mod Projection;

/// How many hexadecimal characters a projection shows of the build key.
const Width:usize = 12;

/// Render one projection of one identity.
///
/// `Build` supplies the key; `Minimal`, `Version`, `Qualified` and `Filesystem`
/// show its first twelve characters, while `JSON` carries the full key.
pub fn Fn(
	Projection:Projection::Enum,

	Identity:&super::Struct,

	Build:&super::Digest::Type,
) -> String {

	let Key = Short(Build);

	match Projection {
		Projection::Enum::Minimal => format!("{}/{Key}", Identity.Product),

		Projection::Enum::Version => {
			format!("{}+Build.{Key}", Identity.Version)
		},

		Projection::Enum::JSON => {
			format!(
				"{{\"Identity\":{},\"Build\":\"{}\"}}",

				super::Canonical::Fn(super::Profile::Enum::Declared, Identity),

				Build.Text()
			)
		},

		Projection::Enum::Qualified(Each) => {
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

		Projection::Enum::Filesystem(Each) => {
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

/// The display width of a build key, or the key itself when it is shorter.
fn Short(Build:&super::Digest::Type) -> &str {

	let Text = Build.Text();

	match Text.len() > Width {
		true => &Text[..Width],

		false => Text,
	}
}
