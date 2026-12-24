//! # LibraryStore::Projection::Consumer: which modules reference a service symbol
//!
//! ## Contract
//!
//! - `Consumer` rows MUST record one `(service row, referrer module)` pair:
//!   `ID@Module`, symbol, tree-relative module and context.
//! - A consumer without a service or module MUST be refused at write.
//!
//! ## Limits
//!
//! - Rest facts collect references; this family records rows instead of only a
//!   count.
//! - `Service.Dependents` counts; `Consumer` names the referrers.

use Tabular::Storage::Table;

Family! {

	Consumer,

	Schema: "Land.Knowledge.Consumer/dev",

	Table: Tabular::Storage::Table::Contract::Service::Consumer::Const,

	Title: "Consumers",

	Projection: "consumers",

	Field {
		/// The service row key (`ID@Module`) the referrer consumes.
		Service: String,

		/// The service symbol the referrer names.
		Symbol: String,

		/// The tree-relative module that references the symbol.
		Module: String,

		/// The context the referrer module belongs to.
		Context: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Service, Each.Module),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Service.is_empty() || Each.Module.is_empty() {
			return Err(String::from(
				"a consumer needs a service and a module",
			));
		}

		Ok(())
	},

	Message: "every consumer names its service, symbol, module and context",
}

#[path = "Consumer/Context_Of.rs"]
pub mod Context_Of;

#[path = "Consumer/Derive.rs"]
pub mod Derive;

#[path = "Consumer/Write_With.rs"]
pub mod Write_With;

