//! # Constructive::Emit::Cfg::Emit_Cfg_Flags: emit cfg flags from the store
//!
//! ## Contract
//!
//! - `Fn(Directives, Knowledge) -> Result<(), String>`: watch `Knowledge` only
//!   when the store file exists, read the snapshot when present and emit the
//!   `land_cap_*` cfg directives; an absent or unseeded store falls back to
//!   the compiled-in defaults and emits no missing-path watch.
//!
//! ## Limits
//!
//! - Does not create or seed the store; `Rest Fact`/`Maintain` own it.
//! - When the store appears later, the build script reruns on the next watched
//!   input change (a missing path cannot be watched: Cargo treats it as stale
//!   on every build).

/// Emit cfg flags from the store's rails and subscriptions.
pub fn Fn(Directives:&mut Build, Knowledge:&Path) -> Result<(), String> {

	Directives.Watch_Existing(&Knowledge.to_string_lossy());

	// Store-less (R17) and unseeded stores fall back to the compiled-in
	// defaults: the default selection (`Active`) picks the default
	// composition, whose provided capabilities decide the `land_cap_*` flags.
	let Emit_Defaults = |Directives:&mut Build| -> Result<(), String> {
		let Capabilities = Store::Contract::Capability::Defaults();

		let Compositions = Store::Contract::Composition::Defaults();

		let Selection = Store::Contract::Selection::Defaults();

		let Some(Active) = Selection.iter().find(|Each| Each.ID == "Active")

		else {
			return Ok(());
		};

		let Some(Composition) =
			Compositions.iter().find(|Each| Each.ID == Active.Composition)

		else {
			return Ok(());
		};

		let CfgText =
			Store::Build::Emit::Cfg_Flags::Fn(Composition, &Capabilities);

		let (Checks, Values) =
			Compositional::Cfg::Cfg::CfgCfg::Parse_Directives(&CfgText)?;

		for Name in Checks.Names() {
			Directives.Check(Name);
		}

		Directives.From_Cfg(&Values);

		Ok(())
	};

	if !Knowledge.is_file() {
		Directives.Warn(
			"Knowledge.redb is absent (R17); emitting cfg flags from compiled-in \
			 defaults",
		);

		return Emit_Defaults(Directives);
	}

	let Some(Snapshot) =
		Store::Foundation::Snapshot::Emit_Load_Optional::Fn(Knowledge)?
	else {
		Directives.Warn(
			"Knowledge.redb has no `Active` selection row (unseeded store); \
			 emitting cfg flags from compiled-in defaults",
		);

		return Emit_Defaults(Directives);
	};

	let Rails = Snapshot.Rails;

	let Subscriptions = Snapshot.Subscriptions;

	let Active = Snapshot.Active;

	let Capabilities = Snapshot.Capabilities;

	let Compositions = Snapshot.Compositions;

	let Rails = if Compositions.iter().any(|Each| Each.ID == Active.Composition)

	{
		Store::Flow::Rail::Reduce::Fn(
			&Capabilities,

			&Compositions,

			&Snapshot.Routes,

			&Active.Composition,

			&Rails,
		)?
		.0
	} else {
		Directives.Warn(&format!(
			"composition `{}` is absent from Knowledge.redb; keeping stored rails",

			Active.Composition
		));

		Rails
	};

	let Database = Store::Inventory::Query::Database::Store::DatabaseStoreRow::default();

	let Input = Store::Inventory::Query::Table::QueryTable::new(
		&Database,

		Rails,

		Subscriptions,

		Vec::new(),
	);

	let CfgText = Store::Inventory::Query::Cfg::Fn(&Database, Input);

	let (Checks, Values) =
		Compositional::Cfg::Cfg::CfgCfg::Parse_Directives(&CfgText)?;

	for Name in Checks.Names() {
		Directives.Check(Name);
	}

	Directives.From_Cfg(&Values);

	Ok(())
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;
