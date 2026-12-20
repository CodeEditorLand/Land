//! # Store::Subscription: who listens to a rail
//!
//! ## Contract
//!
//! - `Subscription` rows `{ Id, Rail, Consumer, Detail }` MUST declare one rail
//!   subscriber; `Consumer` is `Cfg`, `Projection`, `Gate`, `Build` or `Agent`;
//!   a `Cfg` row's `Detail` is the cfg flag.
//! - Rows MUST be declared through `Family!` (`Projection: "subscriptions"`); a
//!   subscription without rail or consumer, or a `Cfg` subscription without a
//!   flag name, MUST be refused at write.
//!
//! ## Limits
//!
//! - The cfg flag is a subscriber like any other; build, emulator, projections
//!   and gates read the same rails.
//! - No special-case cfg path.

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
			Consumer:String::from(Consumer),

			Detail:String::from(Detail),

			Id:String::from(Id),

			Rail:String::from(Rail),
		}
	};

	vec![
		Row(
			"cfg:CommandRelay",

			"Capability/CommandRelay",

			"Cfg",

			&Compositional::Cfg::Capability_Flag("CommandRelay"),
		),

		Row(
			"cfg:Window",

			"Capability/Window",

			"Cfg",

			&Compositional::Cfg::Capability_Flag("Window"),
		),

		Row(
			"cfg:DocumentService",

			"Capability/DocumentService",

			"Cfg",

			&Compositional::Cfg::Capability_Flag("DocumentService"),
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
			Consumer:String::from("Cfg"),
			Detail:Compositional::Cfg::Capability_Name(&Cap.Feature),
			Id,
			Rail:format!("Capability/{}", Cap.Id),
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Out
}
