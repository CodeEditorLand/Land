//! # Hosted::ExtensionManifest::Section::Validate_Sections: validate declared sections and typed entry rows

/// Validate one manifest's declared sections and typed section entries: every
/// contributes section key must belong to the closed classification, every
/// section entry needs its declared section row and the per-section entry count
/// must equal the declared count. Unknown sections fail instead of vanishing
/// from coverage.
pub fn Fn(
	ID: &str,

	Sections: &[SectionRow],

	Entries: &[SectionEntryRow],
) -> Result<(), String> {
	let mut Declared: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in Sections {
		if ContributionSection::From_Key(&Row.Name).is_none() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is not classified by Hosted::ExtensionManifest::ContributionSection",
				Row.Name
			));
		}

		if Declared.insert(Row.Name.as_str(), Row.Count).is_some() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is declared twice",
				Row.Name
			));
		}
	}

	let mut Counted: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in Entries {
		if ContributionSection::From_Key(&Row.Section).is_none() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is not classified by Hosted::ExtensionManifest::ContributionSection",
				Row.Section
			));
		}

		if !Declared.contains_key(Row.Section.as_str()) {
			return Err(format!(
				"extension {ID}: contributes section entry `{}` has no declared section row",
				Row.Section
			));
		}

		*Counted.entry(Row.Section.as_str()).or_insert(0) += 1;
	}

	for (Name, Count) in &Declared {
		let Seen = Counted.get(Name).copied().unwrap_or(0);

		if Seen != *Count {
			return Err(format!(
				"extension {ID}: contributes section `{Name}` declares {Count} entries but {Seen} typed rows were derived"
			));
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;

use super::super::ContributionSection::Enum as ContributionSection;
use super::super::Row::SectionEntryRow::Struct as SectionEntryRow;
use super::super::Row::SectionRow::Struct as SectionRow;
