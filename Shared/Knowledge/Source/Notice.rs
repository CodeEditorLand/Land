//! # Knowledge::Notice: what an Element announces, and how it asks
//!
//! ## What this is
//!
//! The macro that generates an Element's *Notice*: its name, the artefacts it needs,
//! and a `Poll` that asks the store whether those artefacts exist.
//!
//! ## Why it exists
//!
//! Every Element would otherwise hand-write the same poller against the same tables -
//! four copies of one question, each free to drift. The Notice is generated once from
//! a declaration, so the asking is identical everywhere and an Element adds nothing
//! but its name and its needs.
//!
//! ## What it refuses
//!
//! - A Notice with no needs: an Element that requires nothing still has to say so
//!   explicitly, because "asks for nothing" and "forgot to declare" look the same at
//!   runtime and only one of them is correct.
//! - A silent empty answer: `Poll` reports *why* it is not ready (which claim is
//!   unsatisfied), so a build that does not run can say what it is waiting for.

/// Generate an Element's Notice.
///
/// ```ignore
/// Knowledge::Notice! {
///     Element: "Sky",
///     Needs: [("Rest", "Tree"), ("Worker", "File")],
/// }
/// ```
///
/// Expands to `pub mod Notice` with `Element()`, `Needs()` and `Poll(Store)`.
#[macro_export]
macro_rules! Notice {
	(Element: $Element:expr, Needs: [$(($From:expr, $Kind:expr)),* $(,)?] $(,)?) => {
		pub mod Notice {
			/// The Element this Notice belongs to.
			pub const Element:&str = $Element;

			/// The artefacts it needs before it can run, as (producer, kind).
			pub const Needs:&[(&str, &str)] = &[$(($From, $Kind)),*];

			/// What the store says about this Element's needs.
			#[derive(Debug, Clone, PartialEq, Eq)]
			pub struct Readiness {
				/// True when every need is satisfied.
				pub Ready:bool,

				/// The needs that are not satisfied, as `producer/kind`.
				pub Waiting:Vec<String>,

				/// How many artefacts the store holds in total.
				pub Published:usize,
			}

			/// Ask the store whether this Element can run.
			///
			/// Reads only: a Notice that wrote would make its own answer depend on
			/// having already run.
			pub fn Poll(Store:&std::path::Path) -> Result<Readiness, String> {
				if !Store.is_file() {
					return Err(format!("store absent: `{}`", Store.display()));
				}

				let Inner = redb::Database::open(Store)
					.map_err(|Each| format!("{}: {Each}", Store.display()))?;

				let Read = Inner
					.begin_read()
					.map_err(|Each| format!("{Each}"))?;

				let mut Artefacts:Vec<(String, String)> = Vec::new();

				if let Ok(Table) = Read.open_table($crate::Table::Artefact) {
					for Each in Table.iter().map_err(|E| format!("{E}"))? {
						let (Key, Bytes) = Each.map_err(|E| format!("{E}"))?;

						let _ = Key;

						let Text = std::str::from_utf8(Bytes.value())
							.map_err(|E| format!("{E}"))?
							.to_string();

						let Value:serde_json::Value =
							serde_json::from_str(&Text).map_err(|E| format!("{E}"))?;

						let From = Value
							.get("Element")
							.and_then(|Each| Each.as_str())
							.unwrap_or_default()
							.to_string();

						let Kind = Value
							.get("Kind")
							.and_then(|Each| Each.as_str())
							.unwrap_or_default()
							.to_string();

						Artefacts.push((From, Kind));
					}
				}

				let Published = Artefacts.len();

				let mut Waiting:Vec<String> = Vec::new();

				for (From, Kind) in Needs.iter() {
					let Found = Artefacts
						.iter()
						.any(|(One, Other)| One == From && Other == Kind);

					if !Found {
						Waiting.push(format!("{From}/{Kind}"));
					}
				}

				Ok(Readiness {
					Ready:Waiting.is_empty(),

					Waiting,

					Published,
				})
			}
		}
	};
}
