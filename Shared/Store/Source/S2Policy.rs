//! # Store::S2Policy: a rail as an S2 cell with an on/off state
//!
//! ## What this is
//!
//! `S2Policy` rows: `{ Rail, Cell, State, Digest }` - one rail (a build
//! feature flag, capability, or policy) addressed by an S2 cell and set
//! `On` or `Off`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! Rails were names in `Rail` rows and defines in the build; the S2 plan
//! gives every rail a cell so a subtree of rails can be selected, diffed and
//! reflowed together. A control-flow template's `Ports` reference the rail
//! ids; the cell is the address that groups them.
//!
//! ## What it refuses
//!
//! - A policy without a rail, cell or state.
//! - A cell that is not a 16-hex S2 key.
//! - A state outside `On`, `Off`.
//! - A digest that does not match the row.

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
		crate::Seal::Require(
			"an S2 policy",

			&[("Rail", &Each.Rail), ("Cell", &Each.Cell), ("State", &Each.State)],
		)?;

		crate::S2Cell::Parse_Key(&Each.Cell)?;

		crate::Seal::One_Of(
			"S2 policy",

			&Each.Rail,

			"state",

			&Each.State,

			&["On", "Off"],
		)?;

		crate::Seal::Sealed(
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
	crate::Seal::Digest(&[&Each.Rail, &Each.Cell, &Each.State])
}

/// The state of one rail, or `None` when the rail has no policy row.
pub fn State_Of<'a>(Rows:&'a [Type], Rail:&str) -> Option<&'a str> {
	Rows.iter().find(|Each| Each.Rail == Rail).map(|Each| Each.State.as_str())
}

/// The stored seed policies: the three rails the boot `Advance` template
/// ports, all on, at the face-0 root cell.
fn Defaults_Decl() -> Vec<Type> {
	let Root = crate::S2Cell::Key(1u64 << 60);

	let Rails = [
		"Rail/Capability.TauriIPC",
		"Rail/Feature.Telemetry.Marks",
		"Rail/Policy.Catch",
	];

	let mut Out:Vec<Type> = Vec::new();

	for Rail in Rails {
		let mut Each = Type {
			Rail:String::from(Rail),

			Cell:Root.clone(),

			State:String::from("On"),

			Digest:String::new(),
		};

		Each.Digest = Digest_For(&Each);

		Out.push(Each);
	}

	Out
}
