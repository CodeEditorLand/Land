//! # Store::Subscription: who listens to a rail
//!
//! ## What this is
//!
//! `Subscription` rows: `{ Id, Rail, Consumer, Detail }` - a declared
//! subscriber to a rail stop. `Consumer: Cfg` means `Detail` is the cfg flag
//! (`land_cap_command_relay`) emitted when the rail is `On`; other consumers
//! are `Projection`, `Gate`, `Build`, `Agent`.
//!
//! Declared through `Family!` (`Projection: "subscriptions"`).
//!
//! ## Why it exists
//!
//! The cfg flag is not a special case: it is a subscriber like any other. The
//! build script, the emulator, projections and gates all read the same rails
//! and the same subscription rows, so they cannot disagree about what is on.
//!
//! ## What it refuses
//!
//! - A subscription without a rail or consumer: refused at write.
//! - A `Cfg` subscription without a flag name: refused at write.

Family! {

	Subscription,

	Schema: "Land.Knowledge.Subscription/dev",

	Table: Subscription,

	Title: "Subscriptions",

	Projection: "subscriptions",

	Field {
		Id: String,

		Rail: String,

		Consumer: String,

		Detail: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Rail.is_empty() || Each.Consumer.is_empty() {
			return Err(format!(
				"a subscription needs id, rail and consumer (got `{}` / `{}` / `{}`)",

				Each.Id, Each.Rail, Each.Consumer
			));
		}

		if Each.Consumer == "Cfg" && Each.Detail.is_empty() {
			return Err(format!(
				"subscription `{}` is Cfg but has no flag",

				Each.Id
			));
		}

		Ok(())
	},

	Message: "every subscription names its rail, consumer and detail",
}

/// The authored subscriptions for the current rails.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Id:&str, Rail:&str, Consumer:&str, Detail:&str| {
		Type {
			Id:String::from(Id),

			Rail:String::from(Rail),

			Consumer:String::from(Consumer),

			Detail:String::from(Detail),
		}
	};

	vec![
		Row(
			"cfg:CommandRelay",
			"Capability/CommandRelay",
			"Cfg",
			&Connective::Cfg::Capability_Flag("CommandRelay"),
		),
		Row(
			"cfg:Window",
			"Capability/Window",
			"Cfg",
			&Connective::Cfg::Capability_Flag("Window"),
		),
		Row(
			"cfg:DocumentService",
			"Capability/DocumentService",
			"Cfg",
			&Connective::Cfg::Capability_Flag("DocumentService"),
		),
		Row(
			"projection:Rails",
			"Capability/CommandRelay",
			"Projection",
			"Rails.md",
		),
	]
}

/// Derive the `Cfg` subscriptions mechanically: one per compiled capability
/// (`land_cap_<Feature>` on rail `Capability/<Id>`), plus the authored
/// non-`Cfg` rows (projection subscribers and the like).
pub fn Derive(Capabilities:&[crate::Capability::Type]) -> Vec<Type> {
	let mut Out:Vec<Type> =
		Defaults().into_iter().filter(|Each| Each.Consumer != "Cfg").collect();

	for Cap in Capabilities {
		if !Cap.Compiled || Cap.Feature.is_empty() {
			continue;
		}

		let Id = format!("cfg:{}", Cap.Id);

		if Out.iter().any(|Each| Each.Id == Id) {
			continue;
		}

		Out.push(Type {
			Id,
			Rail:format!("Capability/{}", Cap.Id),
			Consumer:String::from("Cfg"),
			Detail:Connective::Cfg::Capability_Name(&Cap.Feature),
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Out
}
