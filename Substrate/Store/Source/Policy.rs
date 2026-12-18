//! # Store::Policy: the dependency policy the repository authors
//!
//! ## What this is
//!
//! `Policy` rows: `{ Id, Version, Mode, Roots, Digest }` - the authored
//! `Policy.json` recorded as a fact: the format version, the authority mode,
//! the scope roots, and the SHA-256 of the file text. One row
//! (`Id: "Policy"`).
//!
//! Declared through `Family!` (`Projection: "policies"`, `Key_Mode: Summary`).
//!
//! ## Why it exists
//!
//! `Policy.json` stays the authored input - it is also the workspace root
//! marker (`Runtime::Root::Resolve` looks for it) - and recording what it says
//! plus its digest lets the store answer which policy a build saw and lets a
//! check detect a file that changed after the record was written.
//!
//! ## What it refuses
//!
//! - A policy file that is not JSON: reported by name.
//! - A guessed default: an absent file derives no rows, never a default policy
//!   (the resolved policy is `Maintain`'s `Policy::Load`, which merges defaults
//!   over the partial file).

Family! {

	Policy,

	Schema: "Land.Knowledge.Policy/dev",

	Table: Policy,

	Title: "Policy",

	Projection: "policies",

	Key_Mode: Summary,

	Field {
		Id: String,

		Version: u32,

		Mode: String,

		Roots: Vec<String>,

		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Digest.is_empty() {
			return Err(String::from("a policy row needs an id and a digest"));
		}

		Ok(())
	},

	Message: "every policy row names its id, version, mode, roots and digest",
}

/// Derive the policy row from `Policy.json` below `Root`.
pub fn Derive(Root:&std::path::Path) -> Result<Vec<Type>, String> {
	let At = Root.join("Policy.json");

	let Ok(Text) = std::fs::read_to_string(&At) else {
		return Ok(Vec::new());
	};

	let Value:serde_json::Value =
		S!(Context(serde_json::from_str(&Text), At.display()))?;

	let Version = S!(Numbered(Value, "version", 0)) as u32;

	let Mode = S!(Texted(Value, "mode", "")).to_string();

	let Roots:Vec<String> = S!(Value
		.get("scope")
		.and_then(|Each| Each.get("roots"))
		.and_then(::serde_json::Value::as_array)
		|> Map(|Each| {
			S!(
				Each
					|> Iterate
					|> Filtered_Map(|One| One.as_str().map(String::from))
					|> Collect
			)
		})
		|> Default);

	Ok(vec![Type {
		Id:String::from("Policy"),

		Version,

		Mode,

		Roots,

		Digest:crate::Model::Digest_Of(&Text),
	}])
}
