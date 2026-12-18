//! # Store::Capability: what a composition can provide, and whether it compiles in
//!
//! ## What this is
//!
//! The `Capability` table: one authored row per capability - who provides it,
//! whether absence means **compiled out** (`Compiled: true`) or only
//! runtime-gated, the cfg feature name, and the tokens (strings/symbols) that
//! must not appear in a binary where the capability is absent.
//!
//! Declared through `Family!` (with `Projection: "capabilities"`).
//!
//! ## Why it exists
//!
//! A capability absent from a composition must be absent from the compiled
//! artefact, not just skipped at runtime. The record is the constraint:
//! generated cfg flags, per-capability route tables and the expected compile
//! manifest all derive from it.
//!
//! ## What it refuses
//!
//! - A capability without an id or a provider: refused at write.
//! - `Compiled: true` without a feature: a capability that cannot be cfg-gated
//!   is refused rather than silently runtime-gated.

Family! {

	Capability,

	Schema: "Land.Knowledge.Capability/dev",

	Table: Capability,

	Title: "Capabilities",

	Projection: "capabilities",

	Field {
		Id: String,

		Provided_By: String,

		Compiled: bool,

		Feature: String,

		/// The source tree this capability owns (empty when none).
		#[serde(default)]
		Tree: String,

		Tokens: Vec<String>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Provided_By.is_empty() {
			return Err(format!(
				"a capability needs an id and a provider (got `{}` / `{}`)",

				Each.Id, Each.Provided_By
			));
		}

		if Each.Compiled && Each.Feature.is_empty() {
			return Err(format!(
				"capability `{}` is Compiled but has no cfg feature",

				Each.Id
			));
		}

		if Each.Compiled && Each.Tokens.is_empty() {
			return Err(format!(
				"compiled capability `{}` needs tokens",

				Each.Id
			));
		}

		Ok(())
	},

	Message: "every capability has an id and provider; a compiled capability has a feature name and tokens",
}

/// The authored capabilities of the current compositions.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("CommandRelay"),

			Provided_By:String::from("Sky"),

			Compiled:true,

			Feature:Connective::Cfg::Capability_Feature("CommandRelay"),

			Tree:String::from("commands"),

			Tokens:vec![
				String::from("sky://command/execute"),
				String::from("CommandRelay"),
				String::from("SkyCommandRelay"),
				String::from("CloseDocument"),
			],
		},
		Type {
			Id:String::from("Window"),

			Provided_By:String::from("Mountain"),

			Compiled:true,

			Feature:Connective::Cfg::Capability_Feature("Window"),

			Tree:String::from("windows"),

			Tokens:vec![
				String::from("nativeHost:focusWindow"),
				String::from("nativeHost:closeWindow"),
				String::from("nativeHost:maximizeWindow"),
				String::from("nativeHost:minimizeWindow"),
				String::from("nativeHost:setTitle"),
				String::from("nativeHost:getWindows"),
			],
		},
		Type {
			Id:String::from("DocumentService"),

			Provided_By:String::from("Mountain"),

			Compiled:true,

			Feature:Connective::Cfg::Capability_Feature("DocumentService"),

			Tree:String::from("files"),

			Tokens:vec![
				String::from("model:open"),
				String::from("model:close"),
				String::from("model:get"),
				String::from("model:getAll"),
				String::from("model:updateContent"),
				String::from("textFile:read"),
				String::from("textFile:write"),
				String::from("text:open"),
			],
		},
	]
}

/// Derive capabilities from the source trees, keeping the authored rows as
/// overrides: every tree without an authored capability becomes one
/// (`Compiled: false` until a composition selects it; `Tokens` derived from
/// the tree's distinctive ids).
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let Trees = S!(crate::Tree::Read(Store) |> Default);

	let mut Out:Vec<Type> = Defaults();

	for Tree in &Trees {
		let Id = ID_Of(&Tree.Id);

		if Out.iter().any(|Each| Each.Id == Id) {
			continue;
		}

		Out.push(Type {
			Id,
			Provided_By:Tree.Element.clone(),
			Compiled:false,
			Feature:Tree.Id.replace('-', "_"),
			Tree:Tree.Id.clone(),
			Tokens:Tokens_Of(Store, Tree),
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
}

/// The capability id for a tree id: each `-`/`_` part capitalised.
fn ID_Of(Tree:&str) -> String {
	let mut Out = String::new();

	for Part in Tree.split(['-', '_']) {
		let mut Chars = Part.chars();

		if let Some(First) = Chars.next() {
			Out.extend(First.to_uppercase());

			Out.push_str(Chars.as_str());
		}
	}

	Out
}

fn Add_Token(Tokens:&mut std::collections::BTreeSet<String>, Token:&str) {
	if Token.len() >= 4 && !Token.chars().any(|Each| Each.is_whitespace()) {
		Tokens.insert(Token.to_string());
	}
}

/// Distinctive tokens of one tree: service ids and symbols, channel, proxy and
/// command ids that occur under its prefixes (length >= 4, no whitespace,
/// capped at 16).
fn Tokens_Of(Store:&std::path::Path, Tree:&crate::Tree::Type) -> Vec<String> {
	let Owned = |Module:&str| {
		Tree.Prefixes.iter().any(|Prefix| {
			Module == Prefix || Module.starts_with(&format!("{Prefix}/"))
		})
	};

	let mut Tokens:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in S!(crate::Service::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token(&mut Tokens, &Each.Id);

			Add_Token(&mut Tokens, &Each.Symbol);
		}
	}

	for Each in S!(crate::Channel::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token(&mut Tokens, &Each.Id);
		}
	}

	for Each in S!(crate::Proxy::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token(&mut Tokens, &Each.Id);
		}
	}

	for Each in S!(crate::Command::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token(&mut Tokens, &Each.Id);
		}
	}

	Tokens.into_iter().take(16).collect()
}
