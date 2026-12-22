//! # LibraryStore::Column: the typed columns of a declared type
//!
//! ## Contract
//!
//! - `Column` rows `{ Table, Name, Type, Default, AutoInc, Primary, Unique,
//!   Position }` MUST hold one row per property of a declared `Schema` type.
//! - `Derive` MUST read `Schema` rows (interface/type/class) and turn each
//!   property signature into name, type after `:`, default after `=`, and
//!   position.
//! - `Columns` MUST return one table's columns ordered by `Position`; `Indexes`
//!   MUST fold `Primary`/`Unique` columns into index declarations.
//! - A column without a table or name MUST be refused at write; non-property
//!   members and signatures without `:` are skipped.
//!
//! ## Limits
//!
//! - Derived columns only; views, filters, query validation and migration rules
//!   read them.
//! - No second column description.

Family! {

	Column,

	Schema: "Land.Knowledge.Column/dev",

	Table: Column,

	Title: "Columns",

	Projection: "columns",

	Key_Mode: Summary,

	Field {
		/// The declared type (`Schema.Name`).
		Table: String,

		/// The property name.
		Name: String,

		/// The type text after `:` (trimmed), as written.
		Type: String,

		/// The default text after `=` (trimmed), empty when none.
		Default: String,

		/// `true` when the column auto-increments.
		AutoInc: bool,

		/// `true` when the column is the primary key.
		Primary: bool,

		/// `true` when the column is unique.
		Unique: bool,

		/// Declaration position (0-based).
		Position: u32,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Table, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Table.is_empty() || Each.Name.is_empty() {
			return Err(String::from("a column needs a table and a name"));
		}

		Ok(())
	},

	Message: "every column names its table, name, type, default, flags and position",
}

/// One index declaration folded from the columns' `Primary`/`Unique` flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index {

	pub Table:String,

	pub Name:String,

	pub Columns:Vec<String>,

	pub Unique:bool,
}

/// One table's columns, ordered by `Position` then `Name`.
pub fn Columns(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {

	Ok(crate::Family::Select(
		Read(Store)?,

		|Each| Each.Table == Table,

		|Each| (Each.Position, Each.Name.clone()),
	))
}

/// Fold `Primary`/`Unique` columns into index declarations, ordered by
/// `Table` then `Name`.
pub fn Indexes(Store:&std::path::Path) -> Result<Vec<Index>, String> {

	let Row = Read(Store)?;

	let mut Out:Vec<Index> = Vec::new();

	for Each in &Row {
		if Each.Primary {
			Out.push(Index {
				Columns:vec![Each.Name.clone()],
				Name:format!("{}/Primary", Each.Table),
				Table:Each.Table.clone(),
				Unique:true,
			});
		}

		if Each.Unique && !Each.Primary {
			Out.push(Index {
				Columns:vec![Each.Name.clone()],
				Name:format!("{}/Unique/{}", Each.Table, Each.Name),
				Table:Each.Table.clone(),
				Unique:true,
			});
		}
	}

	crate::Family::Sort_By(&mut Out, |Each| {
		(Each.Table.clone(), Each.Name.clone())
	});

	Ok(Out)
}

/// Derive columns from the `Schema` rows: each property member with a `:`
/// type becomes a column, its type and default parsed from the signature.
/// Only types whose `Name` is a family table are derived (the typed rows the
/// store actually holds), so the column set stays bounded to real tables.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let Families:Vec<&str> =
		crate::Family::All().iter().map(|Each| Each.Name).collect();

	let mut Out:Vec<Type> = Vec::new();

	let mut Seen:bbtree::unsync::BBTreeSet<(String, String)> =
		bbtree::unsync::BBTreeSet::new();

	for Schema in crate::Schema::Read(Store)? {
		if !matches!(Schema.Kind.as_str(), "interface" | "type" | "class") {
			continue;
		}

		if !Families.iter().any(|Each| *Each == Schema.Name.as_str()) {
			continue;
		}

		let mut Position:u32 = 0;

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
				AutoInc:false,
				Default:Default_Text.to_string(),
				Name:Name.to_string(),
				Position,
				Primary:false,
				Table:Schema.Name.clone(),
				Type:Type_Text.to_string(),
				Unique:false,
			});

			Position += 1;
		}
	}

	crate::Family::Sort_By(&mut Out, |Each| {
		(Each.Table.clone(), Each.Position)
	});

	Ok(Out)
}
