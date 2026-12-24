//! # LibraryStore::Projection::Subscription: who listens to a rail
//!
//! ## Contract
//!
//! - `Subscription` rows `{ ID, Rail, Consumer, Detail }` MUST declare one rail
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

	Table: Tabular::Storage::Table::Structure::Flow::Subscription::Const,

	Title: "Subscriptions",

	Projection: "subscriptions",

	Field {
		ID: String,

		Rail: String,

		Consumer: String,

		Detail: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Rail.is_empty() || Each.Consumer.is_empty() {
			return Err(format!(
				"a subscription needs id, rail and consumer (got `{}` / `{}` / `{}`)",

				Each.ID, Each.Rail, Each.Consumer
			));
		}

		if Each.Consumer == "Cfg" && Each.Detail.is_empty() {
			return Err(format!(
				"subscription `{}` is Cfg but has no flag",

				Each.ID
			));
		}

		Ok(())
	},

	Message: "every subscription names its rail, consumer and detail",
}

#[path = "Subscription/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Subscription/Derive.rs"]
pub mod Derive;

