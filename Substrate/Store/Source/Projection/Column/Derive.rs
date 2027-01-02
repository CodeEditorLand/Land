//! # LibraryStore::Projection::Column::Derive: derive columns from the `Schema` rows: each property member with a `:` type becomes a column, its type and default parsed from the signature

/// Derive columns from the `Schema` rows: each property member with a `:`
/// type becomes a column, its type and default parsed from the signature.
/// Only types whose `Name` is a family table are derived (the typed rows the
/// store actually holds), so the column set stays bounded to real tables.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Families: Vec<String> = crate::Foundation::Family::All::Fn()
		.iter()
		.map(|Each| Each.Name())
		.collect();

	let mut Out: Vec<Type> = Vec::new();

	let mut Seen: bbtree::unsync::BBTreeSet<(String, String)> =
		bbtree::unsync::BBTreeSet::new();

	for Schema in crate::Contract::Schema::Read(Store)? {
		if !matches!(Schema.Kind.as_str(), "interface" | "type" | "class") {
			continue;
		}

		if !Families.iter().any(|Each| Each == &Schema.Name) {
			continue;
		}

		let mut Position: u32 = 0;

		for Member in &Schema.Members {
			if Member.Kind != "property" {
				continue;
			}

			let Name = Member.Name.trim();

			if Name.is_empty() {
				continue;
			}

			let Signature = Member.Signature.trim();

			let Some((Before, After)) = Signature.split_once(':') else {
				continue;
			};

			let _ = Before;

			let (Type_Text, Default_Text) = match After.split_once('=') {
				Some((Type_Part, Default_Part)) => {
					(
						Type_Part.trim().trim_end_matches([';', ',']).trim(),
						Default_Part.trim().trim_end_matches([';', ',']).trim(),
					)
				},

				None => (After.trim().trim_end_matches([';', ',']).trim(), ""),
			};

			if Type_Text.is_empty() {
				continue;
			}

			if !Seen.insert((Schema.Name.clone(), Name.to_string())) {
				continue;
			}

			Out.push(Type {
				AutoInc: false,
				Default: Default_Text.to_string(),
				Name: Name.to_string(),
				Position,
				Primary: false,
				Table: Schema.Name.clone(),
				Type: Type_Text.to_string(),
				Unique: false,
			});

			Position += 1;
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Table.clone(), Each.Position)
	});

	Ok(Out)
}

use super::*;
