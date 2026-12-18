//! # Store::S2Flow: a flow stored as a cover of sequences
//!
//! ## What this is
//!
//! `S2Flow` rows: `{ Id, Element, Path, Steps, Inputs, Outputs, Reducer,
//! Checks, Parent, Region, Digest }` - one flow: the ordered path of its
//! sequence cells, its `S2Sequence` ids, its inputs and outputs, the reducer
//! that projects it, its checks, its parent flow (for nesting) and its cover.
//! The row is self-sealing.
//!
//! ## Why it exists
//!
//! A flow is the process shape: a sequence of sequences with a reducer and
//! checks. As an S2 row, a parent flow references child flows by cell, and
//! `S2::Reflow` recomputes the cover when any step cell changes - S2 on S2 on
//! S2.
//!
//! ## What it refuses
//!
//! - A flow without an id or element.
//! - A path or region cell that is not a 16-hex S2 key.
//! - A digest that does not match the row.

Family! {

	S2Flow,

	Schema: "Land.Knowledge.S2Flow/dev",

	Table: S2Flow,

	Title: "S2Flows",

	Projection: "s2_flows",

	Key_Mode: Summary,

	Field {
		/// Stable flow id (`S2Flow/Boot.Advance`).
		Id: String,

		/// The Element that owns the flow.
		Element: String,

		/// The ordered path: `>`-joined 16-hex cell keys.
		Path: String,

		/// The `S2Sequence` ids in order.
		Steps: Vec<String>,

		/// The flow's inputs.
		Inputs: Vec<String>,

		/// The flow's outputs.
		Outputs: Vec<String>,

		/// The reducer that projects the flow.
		Reducer: String,

		/// The checks that must pass for the flow.
		Checks: Vec<String>,

		/// The parent flow id, empty for a root flow.
		Parent: String,

		/// The cover: comma-joined 16-hex cell keys.
		Region: String,

		/// SHA-256 over the flow's identity, element, path, steps and cover.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"an S2 flow",

			&[("Id", &Each.Id), ("Element", &Each.Element)],
		)?;

		for Cell in Each.Path.split('>').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		for Cell in Each.Region.split(',').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		crate::Seal::Sealed(
			"S2 flow",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 flow names its id, element, path, steps, inputs, outputs, reducer, checks, parent, region and digest",
}

/// SHA-256 over the flow's identity, element, path, steps, inputs, outputs,
/// reducer, checks, parent and cover.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Element,
		&Each.Path,
		&Each.Steps.join(";"),
		&Each.Inputs.join(","),
		&Each.Outputs.join(","),
		&Each.Reducer,
		&Each.Checks.join(","),
		&Each.Parent,
		&Each.Region,
	])
}

/// The stored seed flow: the boot `Advance` sequence owned by Rest.
fn Defaults_Decl() -> Vec<Type> {
	let Root = crate::S2Cell::Key(1u64 << 60);

	let mut Row = Type {
		Id:String::from("S2Flow/Boot.Advance"),

		Element:String::from("Rest"),

		Path:Root.clone(),

		Steps:vec![String::from("S2Sequence/Boot.Advance")],

		Inputs:vec![String::from("Phase")],

		Outputs:vec![String::from("mark")],

		Reducer:String::from("FlowProjection::Project"),

		Checks:Vec::new(),

		Parent:String::new(),

		Region:Root,

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
