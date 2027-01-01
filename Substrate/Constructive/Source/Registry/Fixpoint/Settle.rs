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
//! - MUST emit every settled expanded target (including `Settlement.rs`) into
//!   `OUT_DIR/Expanded/<File>` through `Eliminate::Stage::Emit::Batch::Fn` in
//!   expanded input order with the same shared provenance producer, so
//!   `LAND_REACTOR_BUILD_PARALLEL` also emits those independent files
//!   concurrently while the default worker count keeps the sequential
//!   `Output::Write_Target` path; the first error in expanded order is returned
//!   as its `String`, duplicate target names fall back to sequential input
//!   order, and an empty target set is `Ok` without reading `OUT_DIR`.
//!
//! ## Limits
//!
//! - One mechanism shared by build scripts; no copied loop.
//! - No family-specific logic in the loop.
//! - Both template and expanded target writes share `Emit::Batch`; the target
//!   loop resolves every path from one `OUT_DIR` read before emitting (the
//!   serial loop read it once per file), and an empty target set writes nothing
//!   without reading it. A missing `OUT_DIR` keeps the `"OUT_DIR is not set"`
//!   refusal before any target is written.
//! - Output path resolution mirrors `Output::Write` (`Dir` when given, else
//!   `OUT_DIR`) and `Output::Write_Target` (`OUT_DIR/Expanded/<File>`), because
//!   the batch needs every path before emitting.
//! - With more than one worker, a failing target job does not cancel jobs
//!   already started, so files after the first failing target in input order
//!   may already be written; the returned error is still the first in input
//!   order and a rerun rewrites every output identically (see
//!   `Eliminate::Stage::Emit::Batch`).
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
	Directives: &mut Build,

	Knowledge: &Path,

	Dir: Option<&Path>,

	Spec: &[Registry_Spec],
) -> Result<usize, String> {
	Directives.Watch_Existing(&Knowledge.to_string_lossy());

	let mut Last_Templates: Vec<(String, String)> = Vec::new();

	match Kernel::Fix::Run::Fn(
		None::<Vec<(String, String)>>,
		8,
		|_Previous, _Pass| {
			let mut Expanded: Vec<(String, String)> = Vec::new();

			let mut Templates: Vec<(String, String)> = Vec::new();

			let mut Files: Vec<(String, usize, String)> = Vec::new();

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

			B!((Fold_Registry(&Receipt)) |> Context("Settlement.rs"))?;

			let Receipt_Template = Settlement_Template(&Files)?;

			Expanded.push(("Settlement.rs".to_string(), Receipt));

			Templates.push(("Settlement.rs".to_string(), Receipt_Template));

			Last_Templates = Templates;

			Ok(Some(Expanded))
		},
	) {
		Ok((Some(Expanded), Pass)) => {
			Write_All(&Last_Templates, Dir)?;

			Write_Targets(&Expanded)?;

			Ok(Pass)
		},

		Ok((None, _)) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},

		Err(Kernel::Fix::Error::FixErrorEnum::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Error::FixErrorEnum::Oscillates { .. })
		| Err(Kernel::Fix::Error::FixErrorEnum::Unsettled { .. }) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},
	}
}

/// Resolve every template's output path in template order exactly as
/// `Output::Write` does: under `Dir` when given, else under `OUT_DIR`.
fn Paths_Of(
	Templates: &[(String, String)],

	Dir: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
	Templates.iter().map(|(File, _)| Path_Of(File, Dir)).collect()
}

/// Resolve one template's output path exactly as `Output::Write` does: under
/// `Dir` when given, else under `OUT_DIR`; a missing `OUT_DIR` keeps the
/// `"OUT_DIR is not set"` refusal.
fn Path_Of(File: &str, Dir: Option<&Path>) -> Result<PathBuf, String> {
	match Dir {
		Some(Dir) => Ok(Dir.join(File)),

		None => {
			Ok(Path::new(
				&Hosted::Environment::Typed::ReadOutDirectory()
					.ok_or_else(|| "OUT_DIR is not set".to_string())?,
			)
			.join(File))
		},
	}
}

/// Build the emit jobs for every template in input order: resolved output
/// path, template text and the shared provenance producer.
fn Jobs_Of<'a>(
	Paths: &'a [PathBuf],

	Templates: &'a [(String, String)],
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
	Templates: &[(String, String)],

	Dir: Option<&Path>,
) -> Result<Vec<bool>, String> {
	let Paths = Paths_Of(Templates, Dir)?;

	Eliminate::Stage::Emit::Batch::Fn(&Jobs_Of(&Paths, Templates))
		.map_err(|Each| Each.to_string())
}

/// `Write_All` with an explicit worker count: the testable core without
/// reading `LAND_REACTOR_BUILD_PARALLEL`.
fn Write_All_With(
	Templates: &[(String, String)],

	Dir: Option<&Path>,

	Workers: usize,
) -> Result<Vec<bool>, String> {
	let Paths = Paths_Of(Templates, Dir)?;

	Eliminate::Stage::Emit::Batch::Fn_With(&Jobs_Of(&Paths, Templates), Workers)
		.map_err(|Each| Each.to_string())
}

/// Resolve every expanded target's output path in expanded order exactly as
/// `Output::Write_Target::Fn` does: `OUT_DIR/Expanded/<File>`. An empty target
/// set resolves to no paths without reading `OUT_DIR`, because the serial loop
/// writes nothing for it; a non-empty set with no `OUT_DIR` keeps the
/// `"OUT_DIR is not set"` refusal.
fn Target_Paths_Of(
	Expanded: &[(String, String)],
) -> Result<Vec<PathBuf>, String> {
	if Expanded.is_empty() {
		return Ok(Vec::new());
	}

	Target_Paths_From(
		Expanded,
		Hosted::Environment::Typed::ReadOutDirectory().as_deref(),
	)
}

/// Pure path-resolution core of `Target_Paths_Of`: `None` mirrors an unset
/// `OUT_DIR`, an empty target set is `Ok` even then, and every non-empty target
/// resolves under `OUT_DIR/Expanded`.
fn Target_Paths_From(
	Expanded: &[(String, String)],

	Out_Directory: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
	if Expanded.is_empty() {
		return Ok(Vec::new());
	}

	let Out_Directory =
		Out_Directory.ok_or_else(|| "OUT_DIR is not set".to_string())?;

	Ok(Target_Paths_In(Expanded, Path::new(Out_Directory)))
}

/// Resolve every expanded target under one `Out_Directory`: `Expanded/<File>`
/// in expanded input order, matching `Output::Write_Target::Fn`.
fn Target_Paths_In(
	Expanded: &[(String, String)],

	Out_Directory: &Path,
) -> Vec<PathBuf> {
	Expanded
		.iter()
		.map(|(File, _)| Out_Directory.join("Expanded").join(File))
		.collect()
}

/// Write every expanded target into `OUT_DIR/Expanded` through the ordered
/// emit batch; returns each file's `changed` flag in expanded input order.
fn Write_Targets(Expanded: &[(String, String)]) -> Result<Vec<bool>, String> {
	let Paths = Target_Paths_Of(Expanded)?;

	Eliminate::Stage::Emit::Batch::Fn(&Jobs_Of(&Paths, Expanded))
		.map_err(|Each| Each.to_string())
}

/// `Write_Targets` under an explicit `Out_Directory` and worker count: the
/// testable core without reading `OUT_DIR` or `LAND_REACTOR_BUILD_PARALLEL`.
fn Write_Targets_Under(
	Expanded: &[(String, String)],

	Out_Directory: &Path,

	Workers: usize,
) -> Result<Vec<bool>, String> {
	let Paths = Target_Paths_In(Expanded, Out_Directory);

	Eliminate::Stage::Emit::Batch::Fn_With(&Jobs_Of(&Paths, Expanded), Workers)
		.map_err(|Each| Each.to_string())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use super::{
	super::Contract::{
		Producer::Const as Producer,
		Registry_Spec::ContractRegistry_Spec as Registry_Spec,
	},
	Fold::Fold_Registry::Fn as Fold_Registry,
	Settlement::{
		Settlement_Registry::Fn as Settlement_Registry,
		Settlement_Template::Fn as Settlement_Template,
	},
};

#[cfg(test)]
mod Tests;
