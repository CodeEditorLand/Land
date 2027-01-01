//! # Identity::Capture: assemble the record a build can state
//!
//! ## Contract
//!
//! - `Fn(&Inventory::IdentityInventory, Lookup) -> Result<(Struct, Evidence)>`: read the
//!   source snapshot, dependency resolution and configuration from `Inventory`
//!   and `Lookup`, take each domain's digest, and return the record with its
//!   readable evidence.
//! - `MUST` write `Schema::Current` under the `Declared` profile (mechanism:
//!   fixed `Schema` and `Profile` locals).
//! - `MUST` record an unreadable snapshot or dependency as `Unresolved` with no
//!   digest (mechanism: `match` and `Take_Ok_Or` map the error to
//!   `Coverage::IdentityCoverageEnum::Unresolved`).
//! - `MUST` set `Composition` to `Unresolved` (mechanism: literal field).
//! - `MUST` take `Product` and `Version` from the package's `Cargo.toml`
//!   (`Manifest::Fn`), falling back to the crate's `CARGO_PKG_NAME` and
//!   `CARGO_PKG_VERSION` when the manifest is absent.
//! - Refuses a missing or undeclared configuration variable (mechanism:
//!   `Result` propagated from `Configuration::Read::Fn` with `?`).
//!
//! ## Limits
//!
//! - Does not read the inventory itself; the caller supplies it.
//! - Does not select providers or composition; `Composition` is always
//!   `Unresolved`.
//! - Does not state why a snapshot or dependency failed; the reason stays in
//!   that domain's reader and the record carries only `Unresolved`.
//! - Does not read the clock or a local path beyond what the inventory and
//!   evidence carry.
//!
//! Because: the build script must be an adapter, not a derivation engine, so
//! every caller produces the same record through one assembly.
//!
//! Implementation detail: `Schema`, `Profile` and `Lock` are used by `Fn`
//! alone.

/// The record this build can state about itself, and the evidence behind it.
///
/// # Errors
///
/// Returns `Err` when the configuration cannot be read: a required variable
/// is unstated, a name is not declared by the inventory, or `rustc` fails.
pub fn Fn<Lookup: Fn(&str) -> Option<String>>(
	Inventory: &super::Inventory::IdentityInventory,

	Lookup: Lookup,
) -> super::Error::Result::ErrorResultType<(
	super::IdentityIdentity,

	super::Evidence::IdentityEvidence,
)> {

	let Schema = super::Schema::IdentitySchema::Current;

	let Profile = super::Profile::IdentityProfile::Declared;

	let Lock = Inventory.Lock.clone();

	let (Revision, Snapshot) = match super::Snapshot::Read::Fn(Inventory) {
		Ok(Each) => {
			(
				super::Coverage::IdentityCoverageEnum::Complete(
					super::Snapshot::Digest::Fn(Schema, Profile, &Each),
				),

				Some(Each),
			)
		},

		Err(_) => (super::Coverage::IdentityCoverageEnum::Unresolved, None),
	};

	let Dependency = M!(Take_Ok_Or(
		super::Dependency::Fn(Schema, Profile, Inventory),

		Each,

		_,

		super::Coverage::IdentityCoverageEnum::Unresolved
	));

	let (Product, Version) =
		super::Manifest::Fn(std::path::Path::new(&Inventory.Package))
			.unwrap_or_else(|| {
				(
					env!("CARGO_PKG_NAME").to_string(),

					env!("CARGO_PKG_VERSION").to_string(),
				)
			});

	let (Configuration, ConfigurationDomain) =
		super::Configuration::Read::Fn(Schema, Profile, Inventory, Lookup)?;

	Ok((
		super::IdentityIdentity {
			Composition: super::Coverage::IdentityCoverageEnum::Unresolved,

			Configuration: ConfigurationDomain,

			Dependency,

			Product,

			Revision,

			Schema,

			Version,
		},

		super::Evidence::IdentityEvidence {
			Configuration: Some(Configuration),

			Lock,

			Snapshot,
		},
	))
}
