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

crate::Family! {

	Capability,

	Schema: "Land.Knowledge.Capability/dev",

	Table: Capability,

	Title: "Capabilities",

	Projection: "capabilities",

	Fields {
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

			Feature:String::from("command_relay"),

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

			Feature:String::from("window"),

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

			Feature:String::from("document_service"),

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
