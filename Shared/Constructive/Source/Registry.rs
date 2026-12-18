//! # Registry: the settled table machinery shared by every build script
//!
//! ## What this is
//!
//! The machinery that turns store rows into `Generated/<Family>.rs` templates:
//! `Write`, the `Emit_Registry!` / `Render_Registry!` / `Table!` macros, the
//! `Registry_Render` / `Registry_Spec` types, `Write_Target`, and the
//! `Settle` fold/expand/fold loop. `Constructive::Emit` declares the table list and
//! re-exports `Settle_Registries` at its old path.
//!
//! ## Why it exists
//!
//! The macros and the settlement loop lived in `Emit.rs` beside the
//! Element-specific emitters, so adding a family and changing the loop read as
//! one file. They are one mechanism; a second build script that wants the same
//! machinery imports this module instead of copying the loop.
//!
//! ## What it refuses
//!
//! - A registry set that does not settle in eight passes: refused by name.
//! - A missing `OUT_DIR`: the expanded form is written to `Target`, so the
//!   variable is required there.

use std::path::Path;

use Connective::Build::Build;

/// Write a generated file to `Dir` when given (a source-tree `Generated`
/// directory), else to `OUT_DIR`.
pub fn Write(File:&str, Text:&str, Dir:Option<&Path>) -> Result<(), String> {
	match Dir {
		Some(Dir) => Store::Emit::Out_At(Dir, File, Text).map(|_| ()),

		None => Store::Emit::Out(File, Text).map(|_| ()),
	}
}

/// Declare an `Emit_<Family>_Registry` writer: read `$Family` rows from the
/// store, render them with `$Render`, and write `$File` into `Dir` (or
/// `OUT_DIR`). The store is watched so a changed `Knowledge.redb` re-runs the
/// build script.
macro_rules! Emit_Registry {
	($Name:ident, $Family:ident, $Render:ident, $File:literal) => {
		pub fn $Name(
			Directives:&mut Connective::Build::Build,

			Knowledge:&std::path::Path,

			Dir:Option<&std::path::Path>,
		) -> Result<(), String> {
			Directives.Watch(&Knowledge.to_string_lossy());

			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			let Text = Store::Emit::$Render(&Rows)?;

			$crate::Registry::Write($File, &Text, Dir)?;

			Ok(())
		}
	};
}

/// Declare the expanded and template renderers for one registry: read
/// `$Family` rows from `Knowledge`, render the expanded text with
/// `$Expanded_Emit` (written into `Target`) and the unexpanded store+walker
/// with `$Template_Emit` (written into `Generated/`).
macro_rules! Render_Registry {
	(
		$Expanded:ident,
		$Template:ident,
		$Family:ident,
		$Expanded_Emit:ident,
		$Template_Emit:ident
	) => {
		fn $Expanded(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Emit::$Expanded_Emit(&Rows)
		}

		fn $Template(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Emit::$Template_Emit(&Rows)
		}
	};
}

/// A renderer that reads the store and returns the generated text.
pub type Registry_Render = fn(&Path) -> Result<String, String>;

/// One settled registry: file name, expanded renderer, template renderer.
pub type Registry_Spec = (&'static str, Registry_Render, Registry_Render);

/// Declare every settled table once: its store-reading writer
/// (`Emit_<Family>_Registry`), its expanded and template renderers
/// (`Render_<Family>`, `Template_<Family>`) and its place in the
/// `Registries()` list the settlement loop walks. One line per table replaces
/// three separate lists.
macro_rules! Table {

	(
		$( (
			$Emit:ident,

			$Render:ident,

			$Template:ident,

			$Family:ident,

			$Expanded:ident,

			$Templated:ident,

			$File:literal
		) ),* $(,)?
	) => {
		$( Emit_Registry!($Emit, $Family, $Expanded, $File); )*

		$( Render_Registry!($Render, $Template, $Family, $Expanded, $Templated); )*

		pub fn Registries() -> Vec<$crate::Registry::Registry_Spec> {
			vec![ $( ( $File, $Render, $Template ) ),* ]
		}
	};
}

/// Write the expanded form into `Target` (`OUT_DIR/Expanded/<File>`): the
/// final expansion the compiler builds from the template in `Generated/`.
fn Write_Target(File:&str, Text:&str) -> Result<(), String> {
	let Out_Dir = std::env::var("OUT_DIR")
		.map_err(|_| "OUT_DIR is not set".to_string())?;

	let Expanded = Path::new(&Out_Dir).join("Expanded");

	Store::Emit::Out_At(&Expanded, File, Text).map(|_| ())
}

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

	let Result = ::Kernel::Fix::Fix(
		None::<Vec<(String, String)>>,
		8,
		|_Previous, _Pass| {
			let mut Expanded:Vec<(String, String)> = Vec::new();

			let mut Templates:Vec<(String, String)> = Vec::new();

			let mut Files:Vec<(String, usize, String)> = Vec::new();

			for (File, Render, Template) in Spec.iter().copied() {
				let Text = Render(Knowledge)?;

				let (Count, Digest, _Rows) = Store::Emit::Fold_Registry(&Text)
					.map_err(|Each| format!("{File}: {Each}"))?;

				let Walker = Template(Knowledge)?;

				Files.push((File.to_string(), Count, Digest));

				Expanded.push((File.to_string(), Text));

				Templates.push((File.to_string(), Walker));
			}

			let Receipt = Store::Emit::Settlement_Registry(&Files)?;

			Store::Emit::Fold_Registry(&Receipt)
				.map_err(|Each| format!("Settlement.rs: {Each}"))?;

			let Receipt_Template = Store::Emit::Settlement_Template(&Files)?;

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

		Err(::Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		Err(::Kernel::Fix::Fix_Error::Oscillates { .. })
		| Err(::Kernel::Fix::Fix_Error::Unsettled { .. }) => {
			Err("generated registries did not settle in 8 passes".to_string())
		},
	}
}

/// Declare every expanded-only table once (a table with no template form):
/// its writer (`Emit_<Family>_Registry`) and a renderer list
/// `Expanded_Registries()` that `Settle_Expanded` writes in one pass. One line
/// per table replaces one build-script step per table.
macro_rules! Table_Expanded {

	( $( ( $Emit:ident, $Family:ident, $Render:ident, $File:literal ) ),* $(,)? ) => {
		$( Emit_Registry!($Emit, $Family, $Render, $File); )*

		pub fn Expanded_Registries() -> Vec<(&'static str, $crate::Registry::Registry_Render)> {
			vec![ $( (
				$File,

				|Knowledge:&std::path::Path| -> Result<String, String> {
					let Rows = if Knowledge.is_file() {
						Store::$Family::Read(Knowledge)?
					} else {
						Vec::new()
					};

					Store::Emit::$Render(&Rows)
				}
			) ),* ]
		}
	};
}

/// Write every expanded-only registry in one pass: render each table's rows
/// and write the file into `Dir` (or `OUT_DIR`). Returns how many were written.
pub fn Settle_Expanded(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,

	Spec:&[(&'static str, Registry_Render)],
) -> Result<usize, String> {
	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Written = 0usize;

	for (File, Render) in Spec.iter().copied() {
		let Text = Render(Knowledge)?;

		Write(File, &Text, Dir)?;

		Written += 1;
	}

	Ok(Written)
}
