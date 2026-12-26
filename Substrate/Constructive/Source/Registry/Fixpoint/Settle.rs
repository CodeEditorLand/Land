//! # Constructive::Registry::Fixpoint::Settle: the registry fixed point
//!
//! ## Contract
//!
//! - Driver: `Kernel::Fix::Run::Fn`; step: render and fold every registry in
//!   `Spec` and return the expanded texts; law: bounded (at most 8 passes);
//!   hole: the `Spec` renderers; gate: `cargo test -p Constructive`.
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
//! - MUST emit the settled templates (including `Settlement.rs`) through
//!   `Eliminate::Stage::Emit::Batch::Fn` in template order with the shared
//!   provenance producer, so `LAND_REACTOR_BUILD_PARALLEL` emits independent
//!   files concurrently while the default (unset/zero) worker count keeps the
//!   sequential `Output::Write` path; the first error in template order is
//!   returned as its `String`, and duplicate template names fall back to
//!   sequential input order.
//!
//! ## Limits
//!
//! - One mechanism shared by build scripts; no copied loop.
//! - No family-specific logic in the loop.
//! - Only the template writes (`Generated/`) are batched; the expanded forms
//!   (`OUT_DIR/Expanded/`) still go through `Write_Target` one at a time.
//! - Output path resolution mirrors `Output::Write` (`Dir` when given, else
//!   `OUT_DIR`), because the batch needs every path before emitting.
//!
//! Because: a generated registry is valid only when rendering and folding it
//! reach the same rows twice in a row.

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
			Write_All(&Last_Templates, Dir)?;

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

/// Resolve every template's output path in template order exactly as
/// `Output::Write` does: under `Dir` when given, else under `OUT_DIR`.
fn Paths_Of(
	Templates:&[(String, String)],

	Dir:Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
	Templates.iter().map(|(File, _)| Path_Of(File, Dir)).collect()
}

/// Resolve one template's output path exactly as `Output::Write` does: under
/// `Dir` when given, else under `OUT_DIR`; a missing `OUT_DIR` keeps the
/// `"OUT_DIR is not set"` refusal.
fn Path_Of(File:&str, Dir:Option<&Path>) -> Result<PathBuf, String> {
	match Dir {
		Some(Dir) => Ok(Dir.join(File)),

		None => {
			Ok(Path::new(
				&std::env::var("OUT_DIR")
					.map_err(|_| "OUT_DIR is not set".to_string())?,
			)
			.join(File))
		},
	}
}

/// Build the emit jobs for every template in input order: resolved output
/// path, template text and the shared provenance producer.
fn Jobs_Of<'a>(
	Paths:&'a [PathBuf],

	Templates:&'a [(String, String)],
) -> Vec<(&'a Path, &'a str, &'a str)> {
	Paths
		.iter()
		.zip(Templates.iter())
		.map(|(At, (_, Text))| (At.as_path(), Text.as_str(), Producer))
		.collect()
}

/// Write every settled template into `Dir` (or `OUT_DIR`) through the ordered
/// emit batch; returns each file's `changed` flag in template order.
fn Write_All(
	Templates:&[(String, String)],

	Dir:Option<&Path>,
) -> Result<Vec<bool>, String> {
	let Paths = Paths_Of(Templates, Dir)?;

	let Jobs = Jobs_Of(&Paths, Templates);

	Eliminate::Stage::Emit::Batch::Fn(&Jobs).map_err(|Each| Each.to_string())
}

/// `Write_All` with an explicit worker count: the testable core without
/// reading `LAND_REACTOR_BUILD_PARALLEL`.
fn Write_All_With(
	Templates:&[(String, String)],

	Dir:Option<&Path>,

	Workers:usize,
) -> Result<Vec<bool>, String> {
	let Paths = Paths_Of(Templates, Dir)?;

	let Jobs = Jobs_Of(&Paths, Templates);

	Eliminate::Stage::Emit::Batch::Fn_With(&Jobs, Workers)
		.map_err(|Each| Each.to_string())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use super::{
	super::{
		Contract::{
			Producer::Const as Producer,
			Registry_Spec::Type as Registry_Spec,
		},
		Output::Write_Target::Fn as Write_Target,
	},
	Fold::Fold_Registry::Fn as Fold_Registry,
	Settlement::{
		Settlement_Registry::Fn as Settlement_Registry,
		Settlement_Template::Fn as Settlement_Template,
	},
};

#[cfg(test)]
mod Tests;
