//! # LibraryStore::Selection: the active composition and host
//!
//! ## Contract
//!
//! - `Selection` rows `{ ID: "Active", Composition, Host }` MUST record the
//!   authored composition/host choice; switching is a record change, not an
//!   environment override.
//! - `Active` MUST read the one active row; a selection without a composition
//!   MUST be refused at write; a missing selection MUST be an explicit error
//!   naming the absent row.
//! - `Derive` MUST return the one composition satisfying the constraint (host,
//!   required/forbidden capabilities); empty host, unsatisfied constraints or
//!   ambiguous matches MUST be refused naming the reason and ids.
//!
//! ## Limits
//!
//! - Rows are declared through `Family!` (`Projection: "selections"`); the
//!   selection drives rails, cfg flags, routes and manifest.
//! - Derivation is entailed by composition and capability rows; never a pick by
//!   order.

Family! {

	Selection,

	Schema: "Land.Knowledge.Selection/dev",

	Table: Selection,

	Title: "Selections",

	Projection: "selections",

	Field {
		ID: String,

		Composition: String,

		Host: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Composition.is_empty() {
			return Err(String::from(
				"a selection needs an id and a composition",
			));
		}

		Ok(())
	},

	Message: "every selection has an id and a composition",
}

/// The default selection, derived from the default `Constraint` constraints.
fn Defaults_Decl() -> Vec<Type> {

	let Wanted = crate::Constraint::Defaults();

	let Active =
		S!(Let_Some(Wanted.iter().find(|Each| Each.ID == "Active"), Active, {
			return Vec::new();
		}));

	let Compositions = crate::Composition::Defaults();

	let Capabilities = crate::Capability::Defaults();

	match Derive(Active, &Compositions, &Capabilities) {
		Ok(Row) => vec![Row],

		Err(_) => Vec::new(),
	}
}

/// The active selection, or an explicit error naming the absent row.
pub fn Active(Store:&std::path::Path) -> Result<Type, String> {

	let Rows = Read(Store)?;

	Rows.into_iter().find(|Each| Each.ID == "Active").ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `Store select <store> \
			 <composition>`",
		)
	})
}

/// Solve the active selection from constraints: the one composition that
/// provides every required capability id and none of the forbidden ids.
///
/// The solver consumes the constraint record: an empty host is refused; no
/// candidate names the first unsatisfied requirement and the compositions
/// tried; more than one candidate names the ambiguity and the candidate ids
/// rather than picking by order.
pub fn Derive(
	Wanted:&crate::Constraint::Type,

	Compositions:&[crate::Composition::Type],

	Capabilities:&[crate::Capability::Type],
) -> Result<Type, String> {

	if Wanted.Host.is_empty() {
		return Err(String::from("a selection needs a host"));
	}

	let Tried = Compositions
		.iter()
		.map(|Each| Each.ID.clone())
		.collect::<Vec<_>>()
		.join(", ");

	let Satisfies =
		|Each:&crate::Composition::Type| {
			Wanted.Required.iter().all(|ID| {
				crate::Composition::Provides_With(Capabilities, Each, ID)
			}) && Wanted.Forbidden.iter().all(|ID| {
				!crate::Composition::Provides_With(Capabilities, Each, ID)
			})
		};

	let Candidates:Vec<&crate::Composition::Type> =
		Compositions.iter().filter(|Each| Satisfies(Each)).collect();

	if Candidates.is_empty() {
		let Unsatisfied = Wanted
			.Required
			.iter()
			.map(|ID| ID.as_str())
			.find(|ID| {
				!Compositions.iter().any(|Each| {
					Satisfies(Each)

						&& crate::Composition::Provides_With(
							Capabilities,

							Each,

							ID,
						)
				})
			})
			.or_else(|| {
				Wanted.Forbidden.iter().map(|ID| ID.as_str()).find(|ID| {
					!Compositions.iter().any(|Each| {
						Satisfies(Each)

							&& !crate::Composition::Provides_With(
								Capabilities,

								Each,

								ID,
							)
					})
				})
			})
			.unwrap_or("the requested constraints");

		return Err(format!(
			"no composition satisfies the selection: `{Unsatisfied}` is \
			 unsatisfiable; tried: {Tried}"
		));
	}

	if Candidates.len() > 1 {
		let IDs = Candidates
			.iter()
			.map(|Each| Each.ID.clone())
			.collect::<Vec<_>>()
			.join(", ");

		return Err(format!(
			"selection is ambiguous: {} compositions satisfy the constraints \
			 ({IDs})",
			Candidates.len()
		));
	}

	Ok(Type {
		Composition:Candidates[0].ID.clone(),

		Host:Wanted.Host.clone(),

		ID:String::from("Active"),
	})
}
