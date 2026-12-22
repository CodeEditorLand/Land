//! # Constructive::Registry::Settle: the registry fixed point
//!
//! ## Contract
//!
//! - Driver: `Kernel::Fix::Fix`; step: render and fold every registry in `Spec`
//!   and return the expanded texts; law: bounded (at most 8 passes); hole: the
//!   `Spec` renderers; gate: `cargo test -p Constructive`.
//! - `Settle(Directives, Knowledge, Dir, Spec) -> Result<usize, String>`: fold,
//!   expand, fold the registry set until it settles: render every registry's
//!   expanded text and its unexpanded store+walker template, fold the expanded
//!   text back (parse + `COUNT`/`DIGEST` verification), build the settlement
//!   receipt from the folded digests, and repeat until two consecutive passes
//!   agree (through `Kernel::Fix::Fix`, at most 8 passes). Then write the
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

use Compositional::Build::Build;

use super::{
	Fold_Registry,
	Registry_Spec,
	Settlement_Registry,
	Settlement_Template,
	Write,
	Write_Target,
};

/// Fold, expand, fold the registry set until it settles: render every
/// registry's expanded text and its unexpanded store+walker template, fold the
/// expanded text back (parse + `COUNT`/`DIGEST` verification), build the
/// settlement receipt from the folded digests, and repeat until two
/// consecutive passes agree (through `Kernel::Fix::Fix`, at most 8 passes).
/// Then write the template into `Dir` (`Generated/`), the expanded text into
/// `Target` (`OUT_DIR/Expanded/`) and the receipt template into `Dir` (its
/// expansion into `Target`). Returns the number of passes the settlement took.
pub fn Settle(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,

	Spec:&[Registry_Spec],
) -> Result<usize, String> {

	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Last_Templates:Vec<(String, String)> = Vec::new();

	let Result = Kernel::Fix::Fix(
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

		Err(Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Fix_Error::Oscillates { .. })

		| Err(Kernel::Fix::Fix_Error::Unsettled { .. }) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},
	}
}
