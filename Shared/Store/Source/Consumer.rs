//! # Store::Consumer: which modules reference a service symbol
//!
//! ## What this is
//!
//! The `Consumer` table: one row per (service row, referrer module) pair -
//! the service row key (`Id@Module`), the symbol the referrer names, the
//! tree-relative referrer module and the context it belongs to.
//!
//! ## Why it exists
//!
//! `Service.Dependents` is a count of referrer modules; the substitution
//! programme needs the referrers themselves (which module, in which context,
//! consumes which service) to derive reach and to rank candidates. Rest facts
//! already collects the references per symbol while merging the scan; this
//! family records them as rows instead of dropping them into a count.
//!
//! ## What it refuses
//!
//! - A consumer without a service or a module: refused at write.
//!
//! Schema index: `Consumer` declares the referrer rows of the service graph.

Family! {

	Consumer,

	Schema: "Land.Knowledge.Consumer/dev",

	Table: Consumer,

	Title: "Consumers",

	Projection: "consumers",

	Fields {
		/// The service row key (`Id@Module`) the referrer consumes.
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

/// The context a module path belongs to: the first matching process segment,
/// else `browser/common`.
pub fn Context_Of(Module:&str) -> &'static str {
	for Seg in Module.split('/') {
		match Seg {
			"node" => return "node",

			"electron-main" => return "electron-main",

			"electron-utility" => return "electron-utility",

			"electron-browser" => return "electron-browser",

			"worker" => return "worker",

			_ => {},
		}
	}

	"browser/common"
}

/// Derive the consumer rows from the service rows and the references map: one
/// row per referrer module (the declaring module itself excluded), with the
/// context taken from the referrer's path.
pub fn Derive(
	Services:&[crate::Service::Type],

	References:&std::collections::HashMap<
		String,
		std::collections::HashSet<String>,
	>,
) -> Vec<Type> {
	let mut Out:Vec<Type> = Vec::new();

	for One in Services {
		let Some(Files) = References.get(&One.Symbol) else {
			continue;
		};

		let Key = format!("{}@{}", One.Id, One.Module);

		for File in Files {
			if File == &One.Module {
				continue;
			}

			Out.push(Type {
				Service:Key.clone(),

				Symbol:One.Symbol.clone(),

				Module:File.clone(),

				Context:String::from(Context_Of(File)),
			});
		}
	}

	Out.sort_by(|A, B| {
		A.Service.cmp(&B.Service).then(A.Module.cmp(&B.Module))
	});

	Out
}
