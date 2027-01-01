//! # Hosted::Persistence::Migration: versioned record migration chain

/// Migrates `Record` in place to its declared schema's current version.
///
/// Returns whether the record version changed. Version 0 is the legacy payload
/// normalized by `Record::Decode` (bare JSON object map, or the schema-declared
/// array shape stored under its entry key); each step calls the declared
/// schema's `Migrate(Entries, From)` to upgrade one version until the declared
/// version is reached.
pub fn Apply(
	Record: &mut super::Record::Record,

	Schema: &str,
) -> Result<bool, super::Error::Error> {
	let Domain = super::Schema_Registry::Resolve(Schema);

	let Original = Record.Version;

	Record.Format = super::Record::Format.to_string();

	Record.Schema = Schema.to_string();

	while Record.Version < Domain.Version {
		let From = Record.Version;

		let _Changed = (Domain.Migrate)(&mut Record.Entries, From).map_err(
			|Description| {
				super::Error::Error::Migration {
					From,

					To: From.saturating_add(1),

					Description,
				}
			},
		)?;

		Record.Version = From.saturating_add(1);
	}

	Ok(Original != Record.Version)
}
