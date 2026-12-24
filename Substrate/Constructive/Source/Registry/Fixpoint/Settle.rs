//! # Constructive::Registry::Fixpoint::Settle: the registry fixed point
//!
//! ## Contract
//!
//! - Driver: `Kernel::Fix::Run::Fn`; step: render and fold every registry in
//!   `Spec`
//!   and return the expanded texts; law: bounded (at most 8 passes); hole: the
//!   `Spec` renderers; gate: `cargo test -p Constructive`.
//! - `Fn(Directives, Knowledge, Dir, Spec) -> Result<usize, String>`: fold,
//!   expand, fold the registry set until it settles: render every registry's
//!   expanded text and its unexpanded store+walker template, fold the expanded
//!   text back (parse + `COUNT`/`DIGEST` verification), build the settlement
//!   receipt from the folded digests, and repeat until two consecutive passes
//!   agree (through `Kernel::Fix::Run::Fn`, at most 8 passes). Then write the
//!   template into `Dir` (`Generated/`), the expanded text into `Target`
//!   (`OUT_DIR/Expanded/`) and the receipt template into `Dir` (its expansion
//!   into `Target`). Returns the number of passes the settlement took.
//! - MUST refuse a registry set that does not settle in eight passes with
//!   `"generated registries did not settle in 8 passes"`.
//! - MUST return any render or fold error with its file name.
//!
//! ## Limits
//!
//! - One mechanism shared by build scripts; no copied loop.
//! - No family-specific logic in the loop.
//!
//! Because: a generated registry is valid only when rendering and folding it
//! reach the same rows twice in a row.

use std::path::Path;

use Compositional::Build::Build::Struct as Build;

use super::super::Contract::Registry_Spec::Type as Registry_Spec;

use super::super::Output::Write::Fn as Write;

use super::super::Output::Write_Target::Fn as Write_Target;

use super::Fold::Fold_Registry::Fn as Fold_Registry;

use super::Settlement::Settlement_Registry::Fn as Settlement_Registry;

use super::Settlement::Settlement_Template::Fn as Settlement_Template;

/// Fold, expand, fold the registry set until it settles: render every
/// registry's expanded text and its unexpanded store+walker template, fold the
/// expanded text back (parse + `COUNT`/`DIGEST` verification), build the
/// settlement receipt from the folded digests, and repeat until two
/// consecutive passes agree (through `Kernel::Fix::Run::Fn`, at most 8 passes).
/// Then write the template into `Dir` (`Generated/`), the expanded text into
/// `Target` (`OUT_DIR/Expanded/`) and the receipt template into `Dir` (its
/// expansion into `Target`). Returns the number of passes the settlement took.
pub fn Fn(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,

	Spec:&[Registry_Spec],
) -> Result<usize, String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Last_Templates:Vec<(String, String)> = Vec::new();

	let Result = Kernel::Fix::Run::Fn(
		None::<Vec<(String, String)>>,
		8,
		|_Previous, _Pass| {
			let mut Expanded:Vec<(String, String)> = Vec::new();

			let mut Templates:Vec<(String, String)> = Vec::new();

			let mut Files:Vec<(String, usize, String)> = Vec::new();

			for (File, Render, Template) in Spec.iter().copied() {
				let Text = Render(Knowledge)
					.map_err(|Each| format!("{File}: {Each}"))?;

				let (Count, Digest, _Rows) = Fold_Registry(&Text)
					.map_err(|Each| format!("{File}: {Each}"))?;

				let Walker = Template(Knowledge)
					.map_err(|Each| format!("{File}: {Each}"))?;

				Files.push((File.to_string(), Count, Digest));

				Expanded.push((File.to_string(), Text));

				Templates.push((File.to_string(), Walker));
			}

			let Receipt = Settlement_Registry(&Files)?;

			Fold_Registry(&Receipt)
				.map_err(|Each| format!("Settlement.rs: {Each}"))?;

			let Receipt_Template = Settlement_Template(&Files)?;

			Expanded.push(("Settlement.rs".to_string(), Receipt));

			Templates.push(("Settlement.rs".to_string(), Receipt_Template));

			Last_Templates = Templates;

			Ok(Some(Expanded))
		},
	);

	match Result {
		Ok((Some(Expanded), Pass)) => {
			for (File, Text) in &Last_Templates {
				Write(File, Text, Dir)?;
			}

			for (File, Text) in &Expanded {
				Write_Target(File, Text)?;
			}

			Ok(Pass)
		},

		Ok((None, _)) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},

		Err(Kernel::Fix::Error::Enum::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Error::Enum::Oscillates { .. })
		| Err(Kernel::Fix::Error::Enum::Unsettled { .. }) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},
	}
}
