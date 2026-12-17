//! # Store::Selection: the active composition and destination
//!
//! ## What this is
//!
//! `Selection` rows: `{ Id: "Active", Composition, Destination }` - the
//! authored choice of which composition (and destination) the build is for.
//! Switching composition is a record change, not an environment override.
//!
//! Declared through `Family!` (with `Projection: "selections"` so the write
//! also records `Metadata/selections`); `Active` reads the one active row.
//! `Derive` solves the selection from constraints: given a destination, the
//! required and forbidden capability ids and the composition and capability
//! rows, it returns the one composition that provides every required id and
//! none of the forbidden ones.
//!
//! ## Why it exists
//!
//! The rails are reduced against the selected composition. Keeping the
//! selection as a row means the same single source drives rails, cfg flags,
//! routes and the manifest, and the selection is visible to the REPL, the
//! emulator and the build alike. Deriving the row from constraints makes the
//! combination entailed by the composition and capability records instead of
//! an authored choice that can drift from them.
//!
//! ## What it refuses
//!
//! - A selection without a composition: refused at write.
//! - Reading when no selection exists: an explicit error naming the absent row.
//! - `Derive` with an empty destination: refused, a selection needs one.
//! - `Derive` when no composition satisfies the constraints: an error naming
//!   the first unsatisfied requirement and the composition ids tried.
//! - `Derive` when more than one composition satisfies them: an error naming
//!   the ambiguity and the candidate ids, never a pick by order.

Family! {

	Selection,

	Schema: "Land.Knowledge.Selection/dev",

	Table: Selection,

	Title: "Selections",

	Projection: "selections",

	Fields {
		Id: String,

		Composition: String,

		Destination: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Composition.is_empty() {
			return Err(String::from(
				"a selection needs an id and a composition",
			));
		}

		Ok(())
	},

	Message: "every selection has an id and a composition",
}

/// The default selection, derived from the default `Desired` constraints.
fn Defaults_Decl() -> Vec<Type> {
	let Desired = crate::Desired::Defaults();

	let Some(Active) = Desired.iter().find(|Each| Each.Id == "Active") else {
		return Vec::new();
	};

	let Required:Vec<&str> =
		Active.Required.iter().map(|Each| Each.as_str()).collect();

	let Forbidden:Vec<&str> =
		Active.Forbidden.iter().map(|Each| Each.as_str()).collect();

	let Compositions = crate::Composition::Defaults();

	let Capabilities = crate::Capability::Defaults();

	match Derive(
		&Active.Host,
		&Required,
		&Forbidden,
		&Compositions,
		&Capabilities,
	) {
		Ok(Row) => vec![Row],

		Err(_) => Vec::new(),
	}
}

/// The active selection, or an explicit error naming the absent row.
pub fn Active(Store:&std::path::Path) -> Result<Type, String> {
	let Rows = Read(Store)?;

	Rows.into_iter().find(|Each| Each.Id == "Active").ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `store select <store> \
			 <composition>`",
		)
	})
}

/// Solve the active selection from constraints: the one composition that
/// provides every required capability id and none of the forbidden ids.
///
/// An empty destination is refused; no candidate names the first unsatisfied
/// requirement and the compositions tried; more than one candidate names the
/// ambiguity and the candidate ids rather than picking by order.
pub fn Derive(
	Host:&str,
	Required:&[&str],
	Forbidden:&[&str],
	Compositions:&[crate::Composition::Type],
	Capabilities:&[crate::Capability::Type],
) -> Result<Type, String> {
	if Host.is_empty() {
		return Err(String::from("a selection needs a destination"));
	}

	let Tried = Compositions
		.iter()
		.map(|Each| Each.Id.clone())
		.collect::<Vec<_>>()
		.join(", ");

	let Satisfies = |Each:&crate::Composition::Type| {
		Required.iter().all(|Id| {
			crate::Composition::Provides_With(Capabilities, Each, Id)
		}) && Forbidden.iter().all(|Id| {
			!crate::Composition::Provides_With(Capabilities, Each, Id)
		})
	};

	let Candidates:Vec<&crate::Composition::Type> =
		Compositions.iter().filter(|Each| Satisfies(Each)).collect();

	if Candidates.is_empty() {
		let Unsatisfied = Required
			.iter()
			.copied()
			.find(|Id| {
				!Compositions.iter().any(|Each| {
					Satisfies(Each)
						&& crate::Composition::Provides_With(
							Capabilities,
							Each,
							Id,
						)
				})
			})
			.or_else(|| {
				Forbidden.iter().copied().find(|Id| {
					!Compositions.iter().any(|Each| {
						Satisfies(Each)
							&& !crate::Composition::Provides_With(
								Capabilities,
								Each,
								Id,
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
		let Ids = Candidates
			.iter()
			.map(|Each| Each.Id.clone())
			.collect::<Vec<_>>()
			.join(", ");

		return Err(format!(
			"selection is ambiguous: {} compositions satisfy the \
			 constraints ({Ids})",
			Candidates.len()
		));
	}

	Ok(Type {
		Id:String::from("Active"),

		Composition:Candidates[0].Id.clone(),

		Destination:Host.to_string(),
	})
}
