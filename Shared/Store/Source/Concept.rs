//! # Store::Concept: the store's model concepts, organised as rows
//!
//! ## What this is
//!
//! `Concept` rows: `{ Id, Title, Family, Source, Definition, Status, Digest }`
//! - one record per design concept the store carries. `Family` is the Store
//! family that implements it (or the related one), `Source` the `Reference` id
//! it is grafted to (`spacetime`, `xstate`, `land`), `Definition` one line in
//! Land's voice, `Status` is `Adopted`, `Partial` or `Planned`, and `Digest`
//! is SHA-256 over `Id|Title|Family|Source|Definition|Status` checked at write
//! so a concept cannot be edited without re-sealing. `For_Family(Store,
//! Family)` returns the concepts of one family; `Set_Digest(Rows)` seals the
//! whole concept set.
//!
//! ## Why it exists
//!
//! The concepts were prose in doc boxes and a free-text `Concepts` list on
//! `Reference`: impossible to gate, count or freeze. As rows each concept has
//! an identity, an owning family, a reference graft, a status and a seal; the
//! set has one digest a build can pin; `Generated/Concepts.rs` materialises
//! the registry for the binary like every other table.
//!
//! ## What it refuses
//!
//! - A concept without id, title, family, source or definition: refused.
//! - A status outside `Adopted` / `Partial` / `Planned`: refused.
//! - A digest that does not match the row: refused (self-sealing).

Family! {

	Concept,

	Schema: "Land.Knowledge.Concept/dev",

	Table: Concept,

	Title: "Concepts",

	Projection: "concepts",

	Keys: Summary,

	Fields {
		/// The concept id (`Reducer`, `Freeze`, ...).
		Id: String,

		/// The human title.
		Title: String,

		/// The Store family that implements the concept.
		Family: String,

		/// The `Reference` id the concept is grafted to.
		Source: String,

		/// One-line definition in Land's voice.
		Definition: String,

		/// `Adopted` | `Partial` | `Planned`.
		Status: String,

		/// SHA-256 over `Id|Title|Family|Source|Definition|Status`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Title.is_empty()

			|| Each.Family.is_empty()

			|| Each.Source.is_empty()

			|| Each.Definition.is_empty()

		{
			return Err(String::from(
				"a concept needs an id, title, family, source and definition",
			));
		}

		if !matches!(Each.Status.as_str(), "Adopted" | "Partial" | "Planned") {
			return Err(format!(
				"a concept status is Adopted, Partial or Planned (got `{}`)",

				Each.Status
			));
		}

		let Computed = Digest_For(Each);

		if Each.Digest != Computed {
			return Err(format!(
				"concept `{}` digest `{}` != computed `{Computed}`",

				Each.Id, Each.Digest
			));
		}

		Ok(())
	},

	Message: "every concept names its id, title, family, source, definition, status and digest",
}

/// SHA-256 over the concept's identity and definition.
pub fn Digest_For(Each:&Type) -> String {
	crate::Model::Digest_Of(&format!(
		"{}|{}|{}|{}|{}|{}",
		Each.Id,
		Each.Title,
		Each.Family,
		Each.Source,
		Each.Definition,
		Each.Status
	))
}

/// The seal of a concept set: SHA-256 over `Id|Digest` lines sorted by `Id`.
pub fn Set_Digest(Rows:&[Type]) -> String {
	let mut Lines:Vec<String> = Rows
		.iter()
		.map(|Each| format!("{}|{}", Each.Id, Each.Digest))
		.collect();

	Lines.sort();

	crate::Model::Digest_Of(&Lines.join("\n"))
}

/// The concepts of one family, ordered by `Id`.
pub fn For_Family(
	Store:&std::path::Path,

	Family:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Each.Family == Family).collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}

/// The families that have no `Concept` row naming them.
pub fn Families_Without_Concept(
	Store:&std::path::Path,
) -> Result<Vec<String>, String> {
	let Covered:Vec<String> =
		Read(Store)?.into_iter().map(|Each| Each.Family).collect();

	let mut Out:Vec<String> = Vec::new();

	for Each in crate::Family::All() {
		if Each.Name == "Concept" {
			continue;
		}

		if !Covered.iter().any(|One| One == Each.Name) {
			Out.push(Each.Name.to_string());
		}
	}

	Out.sort();

	Ok(Out)
}

/// Fold the family registry into the concept set: every family with no
/// concept gets one derived from its descriptor (`Id`/`Title`/`Family` = the
/// family name, `Source` = `land`, `Definition` = the family message,
/// `Status` = `Adopted`), sealed with `Digest_For`. Existing concepts win.
pub fn Fold(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?;

	let Covered:Vec<String> =
		Out.iter().map(|Each| Each.Family.clone()).collect();

	for Each in crate::Family::All() {
		if Each.Name == "Concept" {
			continue;
		}

		if Covered.iter().any(|One| One == Each.Name) {
			continue;
		}

		let mut Row = Type {
			Id:Each.Name.to_string(),

			Title:Each.Title.to_string(),

			Family:Each.Name.to_string(),

			Source:String::from("land"),

			Definition:Each.Message.to_string(),

			Status:String::from("Adopted"),

			Digest:String::new(),
		};

		Row.Digest = Digest_For(&Row);

		Out.push(Row);
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}

/// Seal the concept set into a `Freeze` row (`Variant = Build`,
/// `Kind = Concept`, `Target = concepts`, `Key = Set`, `Value` = the JSON
/// string of `Set_Digest`) so a `Lock` covers the concepts with the rest of
/// the variant's freezes.
pub fn Seal(Store:&std::path::Path) -> Result<crate::Freeze::Type, String> {
	let Rows = Read(Store)?;

	let Value = serde_json::to_string(&Set_Digest(&Rows))
		.unwrap_or_else(|_| "\"\"".to_string());

	let mut Row = crate::Freeze::Type {
		Id:String::from("Build/Concept/concepts/Set"),

		Variant:String::from("Build"),

		Kind:String::from("Concept"),

		Target:String::from("concepts"),

		Key:String::from("Set"),

		Value,

		Digest:String::new(),

		Derivation:String::from("Concept::Seal"),
	};

	Row.Digest = crate::Freeze::Digest_For(&Row);

	Ok(Row)
}

fn Defaults_Decl() -> Vec<Type> {
	let Row = |Id:&str,

	           Title:&str,

	           Family:&str,

	           Source:&str,

	           Definition:&str,

	           Status:&str| {
		let mut Each = Type {
			Id:Id.to_string(),

			Title:Title.to_string(),

			Family:Family.to_string(),

			Source:Source.to_string(),

			Definition:Definition.to_string(),

			Status:Status.to_string(),

			Digest:String::new(),
		};

		Each.Digest = Digest_For(&Each);

		Each
	};

	vec![
		Row(
			"Reducer",
			"Reducer",
			"Reducer",
			"spacetime",
			"the only way to mutate tables; one transaction per invocation",
			"Adopted",
		),
		Row(
			"Transaction",
			"Transaction",
			"Family",
			"spacetime",
			"a reducer and its hooks commit or roll back as one unit",
			"Adopted",
		),
		Row(
			"Context",
			"Invocation context",
			"Context",
			"spacetime",
			"sender, timestamp, connection and auth of the invocation",
			"Adopted",
		),
		Row(
			"Lifecycle",
			"Lifecycle",
			"Reducer",
			"spacetime",
			"Init, Connected, Disconnected and Upgrade reducers dispatched by \
			 lifecycle",
			"Adopted",
		),
		Row(
			"Schedule",
			"Schedule",
			"Schedule",
			"spacetime",
			"a row with a time triggers a reducer or procedure",
			"Adopted",
		),
		Row(
			"EventTable",
			"Event table",
			"Family",
			"spacetime",
			"rows visible inside the transaction and cleared at commit",
			"Adopted",
		),
		Row(
			"Hook",
			"Hook",
			"Hook",
			"land",
			"a reducer attached to a table write, inside the same transaction",
			"Adopted",
		),
		Row(
			"Connection",
			"Connection",
			"Connection",
			"land",
			"a declared edge between two reducers (Compose, After, Before)",
			"Adopted",
		),
		Row(
			"Commitlog",
			"Commitlog",
			"Commitlog",
			"spacetime",
			"append-only record of committed transactions (sequence, digest, \
			 write set)",
			"Partial",
		),
		Row(
			"Migration",
			"Migration",
			"Migration",
			"spacetime",
			"safe-change allow-list and schema-drift gate",
			"Partial",
		),
		Row(
			"Visibility",
			"Visibility",
			"Family",
			"spacetime",
			"Public or Internal visibility per family",
			"Adopted",
		),
		Row(
			"Freeze",
			"Freeze",
			"Freeze",
			"land",
			"a constant frozen for a build variant, self-sealing",
			"Adopted",
		),
		Row(
			"Lock",
			"Lock",
			"Lock",
			"land",
			"the sealed freeze set of one variant (count and set digest)",
			"Adopted",
		),
		Row(
			"View",
			"View",
			"View",
			"spacetime",
			"read-only derived declaration; refresh by Reading(table)",
			"Partial",
		),
		Row(
			"ProducedBy",
			"Producer edge",
			"Produced_By",
			"land",
			"which tool produced an artefact, at which profile, under which \
			 lock",
			"Adopted",
		),
		Row(
			"Subscription",
			"Subscription",
			"Subscription",
			"spacetime",
			"client query snapshot and deltas per transaction",
			"Planned",
		),
		Row(
			"Module",
			"Module",
			"Extension",
			"spacetime",
			"mountable namespaced module composition",
			"Partial",
		),
	]
}
