//! # Store::State: the state of one document (or other family instance)
//!
//! ## What this is
//!
//! `State` rows: `{ Family, Id, Version, ContentDigest, Dirty, Readonly,
//! Orphaned, Encoding, LanguageId }` - one row per live instance of a state
//! family. For `Family: "Document"` it is the edit-flow state the VSCode
//! `textfiles.ts` / `textModel.ts` events describe: the version, the digest of
//! the content, and the dirty / readonly / orphaned flags.
//!
//! Declared through `Family!` (`Keys: Summary`); rows are derived and written
//! by the document-state replay (SPIKE-DocumentState).
//!
//! ## What it refuses
//!
//! - A state without a family, an id or a content digest.

crate::Family! {

	State,

	Schema: "Land.Knowledge.State/dev",

	Table: State,

	Title: "States",

	Projection: "states",

	Keys: Summary,

	Fields {
		Family: String,

		Id: String,

		Version: i64,

		ContentDigest: String,

		Dirty: bool,

		Readonly: bool,

		Orphaned: bool,

		Encoding: String,

		LanguageId: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Family, Each.Id),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty()

			|| Each.Id.is_empty()

			|| Each.ContentDigest.is_empty()

		{
			return Err(String::from(
				"a state needs a family, an id and a content digest",
			));
		}

		Ok(())
	},

	Message: "every state has a family, an id and a content digest",
}

/// Apply one delta to a state: the version advances to `VersionTo`, the
/// content digest becomes `AfterDigest` and `Dirty` becomes `DirtyTo`. A delta
/// for another state, from another version or expecting another digest is
/// refused - replay never silently reorders or skips a step.
pub fn Apply(State:&Type, Delta:&crate::Delta::Type) -> Result<Type, String> {
	if Delta.State != State.Key() {
		return Err(format!(
			"delta is for `{}`, not `{}`",
			Delta.State,
			State.Key()
		));
	}

	if Delta.VersionFrom != State.Version {
		return Err(format!(
			"delta starts at version {}, state is at {}",
			Delta.VersionFrom, State.Version
		));
	}

	if Delta.BeforeDigest != State.ContentDigest {
		return Err(format!(
			"delta expects digest `{}`, state has `{}`",
			Delta.BeforeDigest, State.ContentDigest
		));
	}

	let mut Next = State.clone();

	Next.Version = Delta.VersionTo;

	Next.ContentDigest = Delta.AfterDigest.clone();

	Next.Dirty = Delta.DirtyTo;

	Ok(Next)
}

/// One document step as the event stream reports it: the version the step
/// lands on, the changes it applied, the content digest after it and the
/// dirty flag the workbench reported for it.
pub struct Step {
	pub VersionTo:i64,

	pub Changes:Vec<crate::Delta::Change>,

	pub AfterDigest:String,

	pub Dirty:bool,
}

/// Derive the `Delta` rows and the final `State` from a starting state and the
/// ordered steps: each delta is built from the state before it and then applied
/// through `Apply`, so the derived rows are exactly the ones a replay checks.
pub fn Replay(
	Start:&Type,

	Steps:&[Step],
) -> Result<(Type, Vec<crate::Delta::Type>), String> {
	let mut One = Start.clone();

	let mut Out:Vec<crate::Delta::Type> = Vec::new();

	for Step in Steps {
		let Delta = crate::Delta::Type {
			State:One.Key(),

			VersionFrom:One.Version,

			VersionTo:Step.VersionTo,

			Changes:Step.Changes.clone(),

			BeforeDigest:One.ContentDigest.clone(),

			AfterDigest:Step.AfterDigest.clone(),

			DirtyFrom:One.Dirty,

			DirtyTo:Step.Dirty,
		};

		One = Apply(&One, &Delta)?;

		Out.push(Delta);
	}

	Ok((One, Out))
}
