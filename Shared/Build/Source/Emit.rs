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

/// Emit the command registry from the stored command rows.
pub fn Emit_Command_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Command::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Command_Registry(&Rows)?;

	Write("Commands.rs", &Text, Dir)?;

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

/// Emit the terminal registry from the stored terminal rows.
pub fn Emit_Terminals(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Terminal::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Terminal_Registry(&Rows)?;

	Write("Terminals.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the service registry from the stored service rows.
pub fn Emit_Service_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Service::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Service_Registry(&Rows)?;

	Write("Services.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the boundary registry from the stored boundary rows.
pub fn Emit_Boundary_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Boundary::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Boundary_Registry(&Rows)?;

	Write("Boundaries.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the channel registry from the stored channel rows.
pub fn Emit_Channel_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Channel::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Channel_Registry(&Rows)?;

	Write("Channels.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the proxy registry from the stored proxy rows.
pub fn Emit_Proxy_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Proxy::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Proxy_Registry(&Rows)?;

	Write("Proxies.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the extension-point registry from the stored rows.
pub fn Emit_ExtensionPoint_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::ExtensionPoint::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::ExtensionPoint_Registry(&Rows)?;

	Write("ExtensionPoints.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the state-family registry from the stored rows.
pub fn Emit_StateFamily_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::StateFamily::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::StateFamily_Registry(&Rows)?;

	Write("StateFamilies.rs", &Text, Dir)?;

	Ok(())
}

/// Emit the menu registry from the stored rows.
pub fn Emit_Menu_Registry(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Menu::Read(Knowledge)?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Menu_Registry(&Rows)?;

	Write("Menus.rs", &Text, Dir)?;

	Ok(())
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
