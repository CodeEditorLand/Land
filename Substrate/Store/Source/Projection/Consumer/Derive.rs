//! # LibraryStore::Projection::Consumer::Derive: derive consumer rows from the service rows and references map: one row per referrer module (declaring module excluded), with context from the referrer's path

/// Derive the consumer rows from the service rows and the references map: one
/// row per referrer module (the declaring module itself excluded), with the
/// context taken from the referrer's path.
pub fn Fn(
	Services: &[crate::Contract::Service::Type],

	References: &BBTreeMap<String, BBTreeSet<String>>,
) -> Vec<Type> {
	let mut Out: Vec<Type> = Vec::new();

	for One in Services {
		let Files = S!(Let_Some(References.get(&One.Symbol), Files, {
			continue;
		}));

		let Key = format!("{}@{}", One.ID, One.Module);

		for File in Files {
			if File == &One.Module {
				continue;
			}

			Out.push(Type {
				Context: String::from(Context_Of::Fn(File)),

				Module: File.clone(),

				Service: Key.clone(),

				Symbol: One.Symbol.clone(),
			});
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Service.clone(), Each.Module.clone())
	});

	Out
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::*;
