//! # Build::Emit: generated build artifacts from the knowledge store
//!
//! ## What this is
//!
//! The Store-backed build emitters shared by Element build scripts: cfg flags,
//! command registry, route registration, terminal registry, the Sky/Pages
//! notice check, and the protocol-authority comparison. Each takes the build
//! directive record and the store path; none reads a hardcoded project path.
//!
//! ## Why it exists
//!
//! These emitters are identical for every Element that builds from
//! `Knowledge.redb`; keeping them beside `Build` lets a build script stay a
//! declaration pipeline instead of carrying Store orchestration.
//!
//! ## What it refuses
//!
//! - A missing store: registry/cfg emitters emit nothing rather than failing;
//!   the notice check refuses naming the missing artefact.
//! - A malformed cfg directive: parsing fails before any directive is recorded.

use std::path::Path;

use Backplane::Build::Build;

/// Emit cfg flags from the store's rails and subscriptions.
pub fn Emit_Cfg_Flags(
	Directives:&mut Build,

	Knowledge:&Path,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Rails = Store::Rail::Read(Knowledge)?;

	let Subscriptions = Store::Subscription::Read(Knowledge)?;

	let Active = Store::Selection::Active(Knowledge)?;

	let Capabilities = Store::Capability::Read(Knowledge).unwrap_or_default();

	let Compositions = Store::Composition::Read(Knowledge).unwrap_or_default();

	let Routes = Store::Route::Read(Knowledge).unwrap_or_default();

	let Rails = Store::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active.Composition,
		&Rails,
	)?
	.0;

	let Database = Store::Query::Database::Store::default();

	let Input = Store::Query::Tables::Struct::new(
		&Database,
		Rails,
		Subscriptions,
		Vec::new(),
	);

	let CfgText = Store::Query::Cfg::Fn(&Database, Input);

	let (Checks, Values) = Backplane::Cfg::Cfg::Parse_Directives(&CfgText)?;

	for Name in Checks.Names() {
		Directives.Check(Name);
	}

	Directives.From_Cfg(&Values);

	Ok(())
}

/// Write a generated file to `Dir` when given (a source-tree `Generated`
/// directory), else to `OUT_DIR`.
fn Write(File:&str, Text:&str, Dir:Option<&Path>) -> Result<(), String> {
	match Dir {
		Some(Dir) => Store::Emit::Out_At(Dir, File, Text).map(|_| ()),

		None => Store::Emit::Out(File, Text).map(|_| ()),
	}
}

/// Declare an `Emit_<Family>_Registry` writer: read `$Family` rows from the
/// store, render them with `$Render`, and write `$File` into `Dir` (or
/// `OUT_DIR`). The store is watched so a changed `Knowledge.redb` re-runs the
/// build script.
macro_rules! Emit_Registry {
	($Name:ident, $Family:ident, $Render:ident, $File:literal) => {
		pub fn $Name(
			Directives:&mut Build,

			Knowledge:&Path,

			Dir:Option<&Path>,
		) -> Result<(), String> {
			Directives.Watch(&Knowledge.to_string_lossy());

			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			let Text = Store::Emit::$Render(&Rows)?;

			Write($File, &Text, Dir)?;

			Ok(())
		}
	};
}

Emit_Registry!(Emit_Command_Registry, Command, Command_Registry, "Commands.rs");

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
		Rows = Store::Route::Read(Knowledge)?;

		Capabilities = Store::Capability::Read(Knowledge)?;

		let Existing = Store::Rail::Read(Knowledge).unwrap_or_default();

		let Active = Store::Selection::Active(Knowledge)?;

		let Compositions = Store::Composition::Read(Knowledge)?;

		Rails = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Rows,
			&Active.Composition,
			&Existing,
		)?
		.0;
	}

	let Text =
		Store::Emit::Route_Registration_For(&Rails, &Rows, &Capabilities)?;

	Write("Routes.rs", &Text, Dir)?;

	Ok(())
}

Emit_Registry!(Emit_Terminals, Terminal, Terminal_Registry, "Terminals.rs");

Emit_Registry!(Emit_Service_Registry, Service, Service_Registry, "Services.rs");

Emit_Registry!(
	Emit_Boundary_Registry,
	Boundary,
	Boundary_Registry,
	"Boundaries.rs"
);

Emit_Registry!(Emit_Channel_Registry, Channel, Channel_Registry, "Channels.rs");

Emit_Registry!(Emit_Proxy_Registry, Proxy, Proxy_Registry, "Proxies.rs");

Emit_Registry!(
	Emit_ExtensionPoint_Registry,
	ExtensionPoint,
	ExtensionPoint_Registry,
	"ExtensionPoints.rs"
);

Emit_Registry!(
	Emit_StateFamily_Registry,
	StateFamily,
	StateFamily_Registry,
	"StateFamilies.rs"
);

Emit_Registry!(Emit_Menu_Registry, Menu, Menu_Registry, "Menus.rs");

Emit_Registry!(Emit_Host_Registry, Host, Host_Registry, "Hosts.rs");

Emit_Registry!(
	Emit_HostEntry_Registry,
	HostEntry,
	HostEntry_Registry,
	"HostEntries.rs"
);

Emit_Registry!(
	Emit_Capability_Registry,
	Capability,
	Capability_Registry,
	"Capabilities.rs"
);

Emit_Registry!(Emit_Event_Registry, Event, Event_Registry, "Events.rs");

Emit_Registry!(
	Emit_Condition_Registry,
	Condition,
	Condition_Registry,
	"Conditions.rs"
);

Emit_Registry!(
	Emit_Extension_Registry,
	Extension,
	Extension_Registry,
	"Extensions.rs"
);

Emit_Registry!(
	Emit_Keybinding_Registry,
	Keybinding,
	Keybinding_Registry,
	"Keybindings.rs"
);

Emit_Registry!(Emit_Mined_Registry, Mined, Mined_Registry, "Mined.rs");

Emit_Registry!(
	Emit_Requirement_Registry,
	Requirement,
	Requirement_Registry,
	"Requirements.rs"
);

Emit_Registry!(Emit_Hook_Registry, Hook, Hook_Registry, "Hooks.rs");

Emit_Registry!(
	Emit_Consumer_Registry,
	Consumer,
	Consumer_Registry,
	"Consumers.rs"
);

Emit_Registry!(Emit_Schema_Registry, Schema, Schema_Registry, "Schemas.rs");

/// Declare the expanded and template renderers for one registry: read
/// `$Family` rows from `Knowledge`, render the expanded text with
/// `$Expanded_Emit` (written into `Target`) and the unexpanded store+walker
/// with `$Template_Emit` (written into `Generated/`).
macro_rules! Render_Registry {
	(
		$Expanded:ident,
		$Template:ident,
		$Family:ident,
		$Expanded_Emit:ident,
		$Template_Emit:ident
	) => {
		fn $Expanded(Knowledge:&Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Emit::$Expanded_Emit(&Rows)
		}

		fn $Template(Knowledge:&Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Emit::$Template_Emit(&Rows)
		}
	};
}

Render_Registry!(
	Render_Service,
	Template_Service,
	Service,
	Service_Registry,
	Service_Template
);

Render_Registry!(
	Render_Boundary,
	Template_Boundary,
	Boundary,
	Boundary_Registry,
	Boundary_Template
);

Render_Registry!(
	Render_Channel,
	Template_Channel,
	Channel,
	Channel_Registry,
	Channel_Template
);

Render_Registry!(
	Render_Proxy,
	Template_Proxy,
	Proxy,
	Proxy_Registry,
	Proxy_Template
);

Render_Registry!(
	Render_ExtensionPoint,
	Template_ExtensionPoint,
	ExtensionPoint,
	ExtensionPoint_Registry,
	ExtensionPoint_Template
);

Render_Registry!(
	Render_StateFamily,
	Template_StateFamily,
	StateFamily,
	StateFamily_Registry,
	StateFamily_Template
);

Render_Registry!(
	Render_Menu,
	Template_Menu,
	Menu,
	Menu_Registry,
	Menu_Template
);

Render_Registry!(
	Render_Host,
	Template_Host,
	Host,
	Host_Registry,
	Host_Template
);

Render_Registry!(
	Render_HostEntry,
	Template_HostEntry,
	HostEntry,
	HostEntry_Registry,
	HostEntry_Template
);

Render_Registry!(
	Render_Capability,
	Template_Capability,
	Capability,
	Capability_Registry,
	Capability_Template
);

Render_Registry!(
	Render_Extension,
	Template_Extension,
	Extension,
	Extension_Registry,
	Extension_Template
);

Render_Registry!(
	Render_Keybinding,
	Template_Keybinding,
	Keybinding,
	Keybinding_Registry,
	Keybinding_Template
);

Render_Registry!(
	Render_Requirement,
	Template_Requirement,
	Requirement,
	Requirement_Registry,
	Requirement_Template
);

Render_Registry!(
	Render_Hook,
	Template_Hook,
	Hook,
	Hook_Registry,
	Hook_Template
);

type Registry_Render = fn(&Path) -> Result<String, String>;

/// One settled registry: file name, expanded renderer, template renderer.
type Registry_Spec = (&'static str, Registry_Render, Registry_Render);

/// The registry files the settlement loop renders, folds and writes, in order.
const REGISTRIES:&[Registry_Spec] = &[
	("Services.rs", Render_Service, Template_Service),
	("Boundaries.rs", Render_Boundary, Template_Boundary),
	("Channels.rs", Render_Channel, Template_Channel),
	("Proxies.rs", Render_Proxy, Template_Proxy),
	("ExtensionPoints.rs", Render_ExtensionPoint, Template_ExtensionPoint),
	("StateFamilies.rs", Render_StateFamily, Template_StateFamily),
	("Menus.rs", Render_Menu, Template_Menu),
	("Hosts.rs", Render_Host, Template_Host),
	("HostEntries.rs", Render_HostEntry, Template_HostEntry),
	("Capabilities.rs", Render_Capability, Template_Capability),
	("Extensions.rs", Render_Extension, Template_Extension),
	("Keybindings.rs", Render_Keybinding, Template_Keybinding),
	("Requirements.rs", Render_Requirement, Template_Requirement),
	("Hooks.rs", Render_Hook, Template_Hook),
];

/// Write the expanded form into `Target` (`OUT_DIR/Expanded/<File>`): the
/// final expansion the compiler builds from the template in `Generated/`.
fn Write_Target(File:&str, Text:&str) -> Result<(), String> {
	let Out_Dir = std::env::var("OUT_DIR")
		.map_err(|_| "OUT_DIR is not set".to_string())?;

	let Expanded = Path::new(&Out_Dir).join("Expanded");

	Store::Emit::Out_At(&Expanded, File, Text).map(|_| ())
}

/// Fold, expand, fold the registry set until it settles: render every
/// registry's expanded text and its unexpanded store+walker template, fold the
/// expanded text back (parse + `COUNT`/`DIGEST` verification), build the
/// settlement receipt from the folded digests, and repeat until two
/// consecutive passes agree. Then write the template into `Dir` (`Generated/`),
/// the expanded text into `Target` (`OUT_DIR/Expanded/`) and the receipt
/// template into `Dir` (its expansion into `Target`). Returns the number of
/// passes the settlement took.
pub fn Settle_Registries(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<usize, String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Previous:Option<Vec<(String, String)>> = None;

	for Pass in 1..=8usize {
		let mut Expanded:Vec<(String, String)> = Vec::new();

		let mut Templates:Vec<(String, String)> = Vec::new();

		let mut Files:Vec<(String, usize, String)> = Vec::new();

		for (File, Render, Template) in REGISTRIES {
			let Text = Render(Knowledge)?;

			let (Count, Digest, _Rows) = Store::Emit::Fold_Registry(&Text)
				.map_err(|Each| format!("{File}: {Each}"))?;

			let Walker = Template(Knowledge)?;

			Files.push(((*File).to_string(), Count, Digest));

			Expanded.push(((*File).to_string(), Text));

			Templates.push(((*File).to_string(), Walker));
		}

		let Receipt = Store::Emit::Settlement_Registry(&Files)?;

		Store::Emit::Fold_Registry(&Receipt)
			.map_err(|Each| format!("Settlement.rs: {Each}"))?;

		let Receipt_Template = Store::Emit::Settlement_Template(&Files)?;

		Expanded.push(("Settlement.rs".to_string(), Receipt));

		Templates.push(("Settlement.rs".to_string(), Receipt_Template));

		match &Previous {
			Some(Each) if *Each == Expanded => {
				for (File, Text) in &Templates {
					Write(File, Text, Dir)?;
				}

				for (File, Text) in &Expanded {
					Write_Target(File, Text)?;
				}

				return Ok(Pass);
			},

			_ => {
				Previous = Some(Expanded);
			},
		}
	}

	Err("Generated registries did not settle in 8 passes".to_string())
}

/// Refuse when the store still waits for another Element's artefact.
pub fn Verify_Notice(Knowledge:&Path) -> Result<(), String> {
	if !Knowledge.is_file() {
		return Ok(());
	}

	let Needs = [Store::Poll::Need { From:"Sky", Kind:"Pages", Variant:"" }];

	let Readiness = Store::Poll::Fn(Knowledge, &Needs)?;

	if !Readiness.Ready {
		return Err(format!(
			"Mountain waits for: {}",
			Readiness.Waiting.join(", ")
		));
	}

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
