//! # LibraryStore::S2::Policy: a rail as an S2 cell with an on/off state
//!
//! ## Contract
//!
//! - `S2Policy` rows `{ Rail, Cell, State, Digest }` MUST address one rail by a
//!   16-hex S2 cell and set `State` to `On` or `Off`; rows are self-sealing.
//! - A policy without rail, cell or state, a non-16-hex cell, a state outside
//!   `On`/`Off`, or a mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - Cells let a subtree of rails be selected, diffed and reflowed together.
//! - Control-flow templates reference rail ids; the cell groups them.

Family! {

	S2Policy,

	Schema: "Land.Knowledge.S2Policy/dev",

	Table: S2Policy,

	Title: "S2Policies",

	Projection: "s2_policies",

	Key_Mode: Summary,

	Field {
		/// The rail id (`Rail/Capability.TauriIPC`).
		Rail: String,

		/// The S2 cell key (16 lowercase hex digits).
		Cell: String,

		/// `On` | `Off`.
		State: String,

		/// SHA-256 over `Rail|Cell|State`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Rail.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"an S2 policy",

			&[("Rail", &Each.Rail), ("Cell", &Each.Cell), ("State", &Each.State)],
		)?;

		Spatial::Cell::Parse_Key(&Each.Cell)?;

		Operational::Seal::One_Of(
			"S2 policy",

			&Each.Rail,

			"state",

			&Each.State,

			&["On", "Off"],
		)?;

		Operational::Seal::Sealed(
			"S2 policy",

			&Each.Rail,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 policy names its rail, cell, state and digest",
}

/// SHA-256 over the policy's rail, cell and state.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[&Each.Rail, &Each.Cell, &Each.State])
}

/// The state of one rail, or `None` when the rail has no policy row.
pub fn State_Of<'a>(Row:&'a [Type], Rail:&str) -> Option<&'a str> {

	Spatial::Query::Lookup(Row, Rail)
}

impl Spatial::Query::Keyed_Row for Type {

	fn Key(&self) -> &str { &self.Rail }

	fn Value(&self) -> &str { &self.State }
}

/// The stored seed policies: the three rails the boot `Advance` template
/// ports, all on, at the face-0 root cell.
fn Defaults_Decl() -> Vec<Type> {

	let Root = Spatial::Cell::Key(1u64 << 60);

	let Rails = [
		"Rail/Capability.TauriIPC",

		"Rail/Feature.Telemetry.Marks",

		"Rail/Policy.Catch",
	];

	let mut Out:Vec<Type> = Vec::new();

	for Rail in Rails {
		let mut Each = Type {
			Cell:Root.clone(),

			Digest:String::new(),

			Rail:String::from(Rail),

			State:String::from("On"),
		};

		Each.Digest = Digest_For(&Each);

		Out.push(Each);
	}

	Out
}
