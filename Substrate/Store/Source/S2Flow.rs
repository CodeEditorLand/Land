//! # Store::S2Flow: a flow stored as a cover of sequences
//!
//! ## Contract
//!
//! - `S2Flow` rows `{ Id, Element, Path, Steps, Inputs, Outputs, Reducer,
//!   Checks, Parent, Region, Digest }` MUST record one flow; path and region
//!   cells are 16-hex S2 keys; rows are self-sealing.
//! - A flow without id or element, a non-16-hex path/region cell, or a
//!   mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - `S2::Reflow` recomputes the cover when any step cell changes; parent flows
//!   reference child flows by cell.
//! - No flow outside the S2 plan.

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
		Checks:Vec::new(),

		Digest:String::new(),

		Element:String::from("Rest"),

		Id:String::from("S2Flow/Boot.Advance"),

		Inputs:vec![String::from("Phase")],

		Outputs:vec![String::from("mark")],

		Parent:String::new(),

		Path:Root.clone(),

		Reducer:String::from("FlowProjection::Project"),

		Region:Root,

		Steps:vec![String::from("S2Sequence/Boot.Advance")],
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
