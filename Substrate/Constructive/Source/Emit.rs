//! # Constructive::Emit: generated build artifacts from the knowledge store
//!
//! ## Contract
//!
//! - Store-backed emitters MUST cover cfg flags, command registry, route
//!   registration, terminal registry, Sky/Pages notice check and
//!   protocol-authority comparison; each MUST take the directive record and
//!   store path; none reads a hardcoded project path.
//! - A missing store MUST emit nothing for registry/cfg and refuse the notice
//!   check naming the missing artefact; a store that exists without an `Active`
//!   selection row (unseeded/empty) MUST fall back to compiled-in defaults (no
//!   cfg flags, empty route registration) with a warning rather than failing
//!   the build; a malformed cfg directive MUST fail before recording.
//!
//! ## Limits
//!
//! - One implementation per Element build script; no Store orchestration in the
//!   script.
//! - No hardcoded project path.

use std::path::Path;

use Compositional::Build::Build;

/// Emit cfg flags from the store's rails and subscriptions.
pub fn Emit_Cfg_Flags(
	Directives:&mut Build,

	Knowledge:&Path,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	// Store-less (R17) and unseeded stores fall back to the compiled-in
	// defaults: the default selection (`Active`) picks the default
	// composition, whose provided capabilities decide the `land_cap_*` flags.
	let Emit_Defaults = |Directives:&mut Build| -> Result<(), String> {
		let Capabilities = Store::Capability::Defaults();

		let Compositions = Store::Composition::Defaults();

		let Selection = Store::Selection::Defaults();

		let Some(Active) = Selection.iter().find(|Each| Each.ID == "Active")
		else {
			return Ok(());
		};

		let Some(Composition) =
			Compositions.iter().find(|Each| Each.ID == Active.Composition)
		else {
			return Ok(());
		};

		let CfgText = Store::Emit::Cfg_Flags(Composition, &Capabilities);

		let (Checks, Values) =
			Compositional::Cfg::Cfg::Parse_Directives(&CfgText)?;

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

	let Some(Snapshot) = Store::Snapshot::Emit_Load_Optional(Knowledge)? else {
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

	let Routes = Snapshot.Routes;

	let Rails = if Compositions.iter().any(|Each| Each.ID == Active.Composition)
	{
		Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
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

	let Database = Store::Query::Database::Store::default();

	let Input = Store::Query::Table::Struct::new(
		&Database,
		Rails,
		Subscriptions,
		Vec::new(),
	);

	let CfgText = Store::Query::Cfg::Fn(&Database, Input);

	let (Checks, Values) = Compositional::Cfg::Cfg::Parse_Directives(&CfgText)?;

	for Name in Checks.Names() {
		Directives.Check(Name);
	}

	Directives.From_Cfg(&Values);

	Ok(())
}

/// Emit the route registration from the stored route rows and active rails.
pub fn Emit_Route_Registration(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Rows = Vec::new();

	let mut Capabilities = Vec::new();

	let mut Rails = Vec::new();

	if Knowledge.is_file() {
		match Store::Snapshot::Emit_Load_Optional(Knowledge)? {
			Some(Snapshot) => {
				Rows = Snapshot.Routes;

				Capabilities = Snapshot.Capabilities;

				let Existing = Snapshot.Rails;

				let Active = Snapshot.Active;

				let Compositions = Snapshot.Compositions;

				Rails = if Compositions
					.iter()
					.any(|Each| Each.ID == Active.Composition)
				{
					Store::Rail::Reduce(
						&Capabilities,
						&Compositions,
						&Rows,
						&Active.Composition,
						&Existing,
					)?
					.0
				} else {
					Directives.Warn(&format!(
						"composition `{}` is absent from Knowledge.redb; \
						 keeping stored rails",
						Active.Composition
					));

					Existing
				};
			},

			None => {
				Directives.Warn(
					"Knowledge.redb has no `Active` selection row (unseeded \
					 store); emitting route registration from compiled-in \
					 defaults",
				);
			},
		}
	}

	let Text =
		Store::Emit::Route_Registration_For(&Rails, &Rows, &Capabilities)?;

	crate::Registry::Write("Routes.rs", &Text, Dir)?;

	Ok(())
}

// The expanded-only tables (no template form): one declaration per table; a
// build script writes them all with `Settle_Expanded_Registries`.
Table_Expanded! {
	(Emit_Command_Registry, Command, Command_Registry, "Commands.rs"),

	(Emit_Terminals, Terminal, Terminal_Registry, "Terminals.rs"),
}

/// Write every expanded-only registry in one pass (the list lives in
/// `Expanded_Registries`). Returns how many files were written.
pub fn Settle_Expanded_Registries(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<usize, String> {
	crate::Registry::Settle_Expanded(
		Directives,
		Knowledge,
		Dir,
		&Expanded_Registries(),
	)
}

// The settled table list: macros and types live in `Registry`; this block
// declares every family once (`Emit_<Family>_Registry`, `Render_*`,
// `Template_*`, and `Registries()`).
Table! {
	(
		Emit_Event_Registry,

		Render_Event,

		Template_Event,

		Event,

		Event_Registry,

		Event_Template,

		"Events.rs"
	),

	(
		Emit_Condition_Registry,

		Render_Condition,

		Template_Condition,

		Condition,

		Condition_Registry,

		Condition_Template,

		"Conditions.rs"
	),

	(
		Emit_Mined_Registry,

		Render_Mined,

		Template_Mined,

		Mined,

		Mined_Registry,

		Mined_Template,

		"Mined.rs"
	),

	(
		Emit_Consumer_Registry,

		Render_Consumer,

		Template_Consumer,

		Consumer,

		Consumer_Registry,

		Consumer_Template,

		"Consumers.rs"
	),

	(
		Emit_Schema_Registry,

		Render_Schema,

		Template_Schema,

		Schema,

		Schema_Registry,

		Schema_Template,

		"Schemas.rs"
	),

	(
		Emit_Service_Registry,

		Render_Service,

		Template_Service,

		Service,

		Service_Registry,

		Service_Template,

		"Services.rs"
	),

	(
		Emit_Boundary_Registry,

		Render_Boundary,

		Template_Boundary,

		Boundary,

		Boundary_Registry,

		Boundary_Template,

		"Boundaries.rs"
	),

	(
		Emit_Channel_Registry,

		Render_Channel,

		Template_Channel,

		Channel,

		Channel_Registry,

		Channel_Template,

		"Channels.rs"
	),

	(
		Emit_Proxy_Registry,

		Render_Proxy,

		Template_Proxy,

		Proxy,

		Proxy_Registry,

		Proxy_Template,

		"Proxies.rs"
	),

	(
		Emit_ExtensionPoint_Registry,

		Render_ExtensionPoint,

		Template_ExtensionPoint,

		ExtensionPoint,

		ExtensionPoint_Registry,

		ExtensionPoint_Template,

		"ExtensionPoints.rs"
	),

	(
		Emit_StateFamily_Registry,

		Render_StateFamily,

		Template_StateFamily,

		StateFamily,

		StateFamily_Registry,

		StateFamily_Template,

		"StateFamilies.rs"
	),

	(
		Emit_Menu_Registry,

		Render_Menu,

		Template_Menu,

		Menu,

		Menu_Registry,

		Menu_Template,

		"Menus.rs"
	),

	(
		Emit_Host_Registry,

		Render_Host,

		Template_Host,

		Host,

		Host_Registry,

		Host_Template,

		"Hosts.rs"
	),

	(
		Emit_HostEntry_Registry,

		Render_HostEntry,

		Template_HostEntry,

		Host::Entry,

		HostEntry_Registry,

		HostEntry_Template,

		"HostEntries.rs"
	),

	(
		Emit_Capability_Registry,

		Render_Capability,

		Template_Capability,

		Capability,

		Capability_Registry,

		Capability_Template,

		"Capabilities.rs"
	),

	(
		Emit_Extension_Registry,

		Render_Extension,

		Template_Extension,

		Extension,

		Extension_Registry,

		Extension_Template,

		"Extensions.rs"
	),

	(
		Emit_Keybinding_Registry,

		Render_Keybinding,

		Template_Keybinding,

		Keybinding,

		Keybinding_Registry,

		Keybinding_Template,

		"Keybindings.rs"
	),

	(
		Emit_Requirement_Registry,

		Render_Requirement,

		Template_Requirement,

		Requirement,

		Requirement_Registry,

		Requirement_Template,

		"Requirement.rs"
	),

	(
		Emit_Hook_Registry,

		Render_Hook,

		Template_Hook,

		Hook,

		Hook_Registry,

		Hook_Template,

		"Hooks.rs"
	),

	(
		Emit_Composition_Registry,

		Render_Composition,

		Template_Composition,

		Composition,

		Composition_Registry,

		Composition_Template,

		"Compositions.rs"
	),

	(
		Emit_Selection_Registry,

		Render_Selection,

		Template_Selection,

		Selection,

		Selection_Registry,

		Selection_Template,

		"Selections.rs"
	),

	(
		Emit_Rail_Registry,

		Render_Rail,

		Template_Rail,

		Rail,

		Rail_Registry,

		Rail_Template,

		"Rails.rs"
	),

	(
		Emit_Subscription_Registry,

		Render_Subscription,

		Template_Subscription,

		Subscription,

		Subscription_Registry,

		Subscription_Template,

		"Subscriptions.rs"
	),

	(
		Emit_Connection_Registry,

		Render_Connection,

		Template_Connection,

		Connection,

		Connection_Registry,

		Connection_Template,

		"Connections.rs"
	),

	(
		Emit_Freeze_Registry,

		Render_Freeze,

		Template_Freeze,

		Freeze,

		Freeze_Registry,

		Freeze_Template,

		"Freezes.rs"
	),

	(
		Emit_Lock_Registry,

		Render_Lock,

		Template_Lock,

		Lock,

		Lock_Registry,

		Lock_Template,

		"Locks.rs"
	),

	(
		Emit_View_Registry,

		Render_View,

		Template_View,

		View,

		View_Registry,

		View_Template,

		"Views.rs"
	),

	(
		Emit_Concept_Registry,

		Render_Concept,

		Template_Concept,

		Concept,

		Concept_Registry,

		Concept_Template,

		"Concepts.rs"
	),

	(
		Emit_Column_Registry,

		Render_Column,

		Template_Column,

		Column,

		Column_Registry,

		Column_Template,

		"Columns.rs"
	),

	(
		Emit_Filter_Registry,

		Render_Filter,

		Template_Filter,

		Filter,

		Filter_Registry,

		Filter_Template,

		"Filters.rs"
	),

	(
		Emit_Listener_Registry,

		Render_Listener,

		Template_Listener,

		Listener,

		Listener_Registry,

		Listener_Template,

		"Listeners.rs"
	),

	(
		Emit_Index_Registry,

		Render_Index,

		Template_Index,

		Index,

		Index_Registry,

		Index_Template,

		"Indexes.rs"
	),
}

/// Fold, expand, fold the registry set until it settles (the loop lives in
/// `Registry::Settle::Settle`), then write the templates into `Dir` and the
/// expanded forms into `Target`. Returns the number of passes the settlement
/// took.
pub fn Settle_Registries(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<usize, String> {
	crate::Registry::Settle::Settle(Directives, Knowledge, Dir, &Registries())
}

/// Refuse when the store still waits for another Element's artefact.
pub fn Verify_Claims(Knowledge:&Path) -> Result<(), String> {
	if !Knowledge.is_file() {
		return Ok(());
	}

	let Claims = Store::Claim::Read(Knowledge, "Mountain")?;

	let Needs:Vec<Store::Poll::Need> = Claims
		.iter()
		.map(|Each| {
			Store::Poll::Need {
				From:Each.From.as_str(),

				Kind:Each.Kind.as_str(),

				Variant:Each.Variant.as_str(),
			}
		})
		.collect();

	let Readiness = Store::Poll::Fn(Knowledge, &Needs)?;

	B!(Guard(
		Readiness.Ready,
		format!("Mountain waits for: {}", Readiness.Waiting.join(", "))
	));

	Ok(())
}

/// Compare a shipped protocol copy against its owner checkout when present.
pub fn Verify_Protocol_Authority(
	Directives:&mut Build,

	Local:&Path,

	Owner:&Path,
) -> Result<(), String> {
	if !Owner.exists() {
		Directives.Warn(
			"Vine is not checked out beside Mountain; `Proto/Vine.proto` was \
			 not verified against its owner",
		);

		return Ok(());
	}

	match std::fs::read(Local).map_err(|Why| Why.to_string())?
		== std::fs::read(Owner).map_err(|Why| Why.to_string())?
	{
		true => {
			Directives.Watch(&Owner.display().to_string());

			Ok(())
		},

		false => {
			Err("`Proto/Vine.proto` differs from `../Vine/Proto/Vine.proto`: \
			     Vine owns the schema and Mountain ships a copy. Copy the \
			     owner's bytes instead of editing the copy here."
				.into())
		},
	}
}
