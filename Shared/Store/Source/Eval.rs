//! # Store::Eval: the value behind a key
//!
//! ## What this is
//!
//! `Eval::Fn(store, key)` evaluates a key to its value: `Family/Id` reads that
//! record (Capability, Composition, Route, Reducer, Feature, Check,
//! Requirement, Flag), and a bare name reads the Element's owned rows
//! (features, reducers, routes, capabilities, requirements). The result is one
//! text block, shared by the `store eval` verb and the REPL.
//!
//! ## Why it exists
//!
//! "Keys of keys" means the values behind the keys: a name like `Mountain` must
//! evaluate to every row it owns, and a key like `Capability/CommandRelay` to
//! its record. One implementation keeps the binary and the REPL answering the
//! same.
//!
//! ## What it refuses
//!
//! - An absent record or Element: named, with the family list.
//! - A key with no value: an explicit `eval: ... is absent`, never a guess.

use std::path::Path;

/// Evaluate one key to its value text.
pub fn Fn(Store:&Path, Key:&str) -> Result<String, String> {
	let (Family, Id) = match Key.split_once('/') {
		Some((Left, Right)) => (Left, Right),

		None => ("Element", Key),
	};

	let mut Out = String::new();

	match Family {
		"Element" => return Element(Store, Id, "all"),

		"Capability" => {
			let Rows = crate::Capability::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Capability {} provided_by={} compiled={} feature={} \
						 tokens={}",
						One.Id,
						One.Provided_By,
						One.Compiled,
						One.Feature,
						One.Tokens.join(",")
					))
				},

				None => {
					Out.push_str(&format!("eval: capability `{Id}` is absent"))
				},
			}
		},

		"Composition" => {
			let Rows = crate::Composition::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Composition {} capabilities={}",
						One.Id,
						One.Capabilities.join(",")
					))
				},

				None => {
					Out.push_str(&format!("eval: composition `{Id}` is absent"))
				},
			}
		},

		"Route" => {
			let Rows = crate::Route::Read(Store)?;

			match Rows.iter().find(|Each| Each.Command == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Route {} handler={} owner={} capability={} state={}",
						One.Command,
						One.Handler,
						One.Owner,
						One.Capability,
						One.State
					))
				},

				None => Out.push_str(&format!("eval: route `{Id}` is absent")),
			}
		},

		"Reducer" => {
			let Rows = crate::Reducer::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Reducer {} element={} kind={} reads={} writes={}",
						One.Id,
						One.Element,
						One.Kind,
						One.Reads.join(","),
						One.Writes.join(",")
					))
				},

				None => {
					Out.push_str(&format!("eval: reducer `{Id}` is absent"))
				},
			}
		},

		"Feature" => {
			let Rows = crate::Feature::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Feature {} element={} capability={} reducer={} \
						 macro={} type={} rails={}",
						One.Id,
						One.Element,
						One.Capability,
						One.Reducer,
						One.Macro,
						if One.Type.is_empty() { "hole" } else { &One.Type },
						One.Rails.join(",")
					))
				},

				None => {
					Out.push_str(&format!("eval: feature `{Id}` is absent"))
				},
			}
		},

		"Check" => {
			let Rows = crate::Check::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Check {} severity={} subject={} message={}",
						One.Id, One.Severity, One.Subject, One.Message
					))
				},

				None => Out.push_str(&format!("eval: check `{Id}` is absent")),
			}
		},

		"Requirement" => {
			let Rows = crate::Requirement::Read(Store)?;

			match Rows.iter().find(|Each| Each.Key() == Key) {
				Some(One) => {
					Out.push_str(&format!(
						"Requirement {} element={} status={} predicate={} \
						 subject={} gate={}",
						One.Key(),
						One.Element,
						One.Status,
						One.Predicate,
						One.Subject,
						One.Gate
					))
				},

				None => {
					Out.push_str(&format!(
						"eval: requirement `{Key}` is absent"
					))
				},
			}
		},

		"Terminal" => {
			let Rows = crate::Terminal::Read(Store)?;

			match Rows.iter().find(|Each| Each.Id == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Terminal {} owner={} kind={} trigger={} code={} \
						 cleanup={} gate={}",
						One.Id,
						One.Owner,
						One.Kind,
						One.Trigger,
						One.Code,
						One.Cleanup.join(" -> "),
						One.Gate
					))
				},

				None => {
					Out.push_str(&format!("eval: terminal `{Id}` is absent"))
				},
			}
		},

		"Need" => {
			let Rows = crate::Need::Read(Store)?;

			match Rows.iter().find(|Each| Each.Tool == Id) {
				Some(One) => {
					Out.push_str(&format!(
						"Need {} use={} reason={} gate={}",
						One.Tool, One.Use, One.Reason, One.Gate
					))
				},

				None => Out.push_str(&format!("eval: need `{Id}` is absent")),
			}
		},

		"Flag" => {
			let Rows = crate::Subscription::Read(Store).unwrap_or_default();

			let Hits:Vec<_> =
				Rows.iter().filter(|Each| Each.Detail == Id).collect();

			Out.push_str(&format!(
				"Flag {} subscription(s)={}",
				Id,
				Hits.len()
			));

			for Each in Hits {
				Out.push_str(&format!(
					"\n  consumer={} detail={}",
					Each.Consumer, Each.Detail
				));
			}
		},

		Other => {
			let Families = [
				"features",
				"reducers",
				"routes",
				"capabilities",
				"requirements",
				"all",
			];

			if Families.contains(&Id) {
				return Element(Store, Other, Id);
			}

			Out.push_str(&format!(
				"eval: unknown key family `{Other}` (Element, Capability, \
				 Composition, Route, Reducer, Feature, Check, Requirement, \
				 Flag; or Element/<family>)"
			));
		},
	}

	Ok(Out)
}

/// Evaluate an Element name to the rows it owns; `Only` filters one family
/// (`features`, `reducers`, `routes`, `capabilities`, `requirements`) or `all`.
fn Element(Store:&Path, Element:&str, Only:&str) -> Result<String, String> {
	let Lower = Element.to_lowercase();

	let Want = |Family:&str| Only == "all" || Only == Family;

	let Features:Vec<_> = if Want("features") {
		crate::Feature::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.to_lowercase() == Lower)
			.collect()
	} else {
		Vec::new()
	};

	let Reducers:Vec<_> = if Want("reducers") {
		crate::Reducer::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.to_lowercase() == Lower)
			.collect()
	} else {
		Vec::new()
	};

	let Routes:Vec<_> = if Want("routes") {
		crate::Route::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Owner.to_lowercase() == Lower)
			.collect()
	} else {
		Vec::new()
	};

	let Capabilities:Vec<_> = if Want("capabilities") {
		crate::Capability::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Provided_By.to_lowercase() == Lower)
			.collect()
	} else {
		Vec::new()
	};

	let Requirements:Vec<_> = if Want("requirements") {
		crate::Requirement::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.to_lowercase() == Lower)
			.collect()
	} else {
		Vec::new()
	};

	let Total = Features.len()
		+ Reducers.len()
		+ Routes.len()
		+ Capabilities.len()
		+ Requirements.len();

	if Total == 0 {
		return Ok(format!(
			"eval: `{Element}` owns no rows for `{Only}` (try `keys` for the \
			 key families)"
		));
	}

	let mut Out = format!("eval {Element}/{Only} -> {Total} row(s)");

	for Each in &Features {
		Out.push_str(&format!(
			"\n  feature      {} type={} rails={}",
			Each.Id,
			if Each.Type.is_empty() { "hole" } else { &Each.Type },
			Each.Rails.join(",")
		));
	}

	for Each in &Reducers {
		Out.push_str(&format!(
			"\n  reducer      {} kind={}",
			Each.Id, Each.Kind
		));
	}

	for Each in &Routes {
		Out.push_str(&format!(
			"\n  route        {} handler={} capability={} state={}",
			Each.Command, Each.Handler, Each.Capability, Each.State
		));
	}

	for Each in &Capabilities {
		Out.push_str(&format!(
			"\n  capability   {} compiled={} feature={}",
			Each.Id, Each.Compiled, Each.Feature
		));
	}

	for Each in &Requirements {
		Out.push_str(&format!(
			"\n  requirement  {} status={} gate={}",
			Each.Id, Each.Status, Each.Gate
		));
	}

	Ok(Out)
}
