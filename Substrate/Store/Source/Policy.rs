//! # Store::Policy: the dependency policy the repository authors
//!
//! ## Contract
//!
//! - `Policy` rows `{ Id, Version, Mode, Roots, Digest }` MUST record the
//!   authored `Policy.json` as one fact (`Id: "Policy"`), including the SHA-256
//!   of its text.
//! - Rows MUST be declared through `Family!` (`Projection: "policies"`,
//!   `Key_Mode: Summary`); a policy file that is not JSON MUST be reported by
//!   name; an absent file MUST derive no rows, never a default policy.
//!
//! ## Limits
//!
//! - `Policy.json` stays the authored input and workspace root marker; the
//!   store answers which policy a build saw and detects later changes.
//! - No guessed default: the resolved policy is `Maintain`'s `Policy::Load`,
//!   which merges defaults over the partial file.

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
