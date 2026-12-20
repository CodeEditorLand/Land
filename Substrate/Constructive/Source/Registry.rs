//! # Registry: the settled table machinery shared by every build script
//!
//! ## Contract
//!
//! - `Write`, `Emit_Registry!`, `Render_Registry!`, `Table!`,
//!   `Registry_Render`, `Registry_Spec`, `Write_Target` and `Settle` MUST turn
//!   store rows into `Generated/<Family>.rs` templates; `Constructive::Emit`
//!   MUST re-export `Settle_Registries`.
//! - A registry set not settling in eight passes MUST be refused by name; a
//!   missing `OUT_DIR` MUST be refused where the expanded form is written.
//!
//! ## Limits
//!
//! - One mechanism shared by build scripts; no copied loop.
//! - No family-specific logic in the loop.

use std::path::Path;

use Compositional::Build::Build;

use proc_macro2::TokenStream;

use quote::quote;

/// The provenance producer stamped on every settled registry file.
const Producer:&str = "Model from Knowledge.redb";

/// Write a generated file to `Dir` when given (a source-tree `Generated`
/// directory), else to `OUT_DIR`.
pub fn Write(File:&str, Text:&str, Dir:Option<&Path>) -> Result<(), String> {

	let At = match Dir {
		Some(Dir) => Dir.join(File),

		None => {
			let Directory = std::env::var("OUT_DIR")
				.map_err(|_| "OUT_DIR is not set".to_string())?;

			Path::new(&Directory).join(File)
		},
	};

	Eliminate::Emit::Write(&At, Text, Producer)
		.map(|_| ())
		.map_err(|Each| Each.to_string())
}

/// Declare an `Emit_<Family>_Registry` writer: read `$Family` rows from the
/// store, render them with `$Render`, and write `$File` into `Dir` (or
/// `OUT_DIR`). The store is watched so a changed `Knowledge.redb` re-runs the
/// build script.
macro_rules! Emit_Registry {

	($Name:ident, $Family:ident $(:: $Family_Sub:ident)?, $Render:ident, $File:literal) => {
		pub fn $Name(
			Directives:&mut Compositional::Build::Build,

			Knowledge:&std::path::Path,

			Dir:Option<&std::path::Path>,
		) -> Result<(), String> {
			Directives.Watch(&Knowledge.to_string_lossy());

			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)?::Read(Knowledge)?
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

		$Family:ident $(:: $Family_Sub:ident)?,

		$Expanded_Emit:ident,

		$Template_Emit:ident
	) => {
		fn $Expanded(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)?::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Emit::$Expanded_Emit(&Rows)
		}

		fn $Template(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)?::Read(Knowledge)?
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

			$Family:ident $(:: $Family_Sub:ident)?,

			$Expanded:ident,

			$Templated:ident,

			$File:literal
		) ),* $(,)?
	) => {
		$( Emit_Registry!($Emit, $Family $(:: $Family_Sub)?, $Expanded, $File); )*

		$( Render_Registry!($Render, $Template, $Family $(:: $Family_Sub)?, $Expanded, $Templated); )*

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

	Eliminate::Emit::Write(&Expanded.join(File), Text, Producer)
		.map(|_| ())
		.map_err(|Each| Each.to_string())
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

	let Result = Kernel::Fix::Fix(
		None::<Vec<(String, String)>>,

		8,

		|_Previous, _Pass| {
			let mut Expanded:Vec<(String, String)> = Vec::new();

			let mut Templates:Vec<(String, String)> = Vec::new();

			let mut Files:Vec<(String, usize, String)> = Vec::new();

			for (File, Render, Template) in Spec.iter().copied() {
				let Text = Render(Knowledge)?;

				let (Count, Digest, _Rows) = Fold_Registry(&Text)
					.map_err(|Each| format!("{File}: {Each}"))?;

				let Walker = Template(Knowledge)?;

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

/// Fold a generated registry back into its rows: parse the text, read
/// `COUNT`, `DIGEST` and `ALL`, and verify that `COUNT` matches the row count
/// and `DIGEST` matches the `|`-joined cells. A mismatch is a failed
/// settlement.
pub fn Fold_Registry(
	Text:&str,
) -> Result<(usize, String, Vec<Vec<String>>), String> {

	let File = syn::parse_file(Text).map_err(|Each| {
		format!("fold: generated text does not parse: {Each}")
	})?;

	let mut Count:Option<usize> = None;

	let mut Digest:Option<String> = None;

	let mut Rows:Option<Vec<Vec<String>>> = None;

	for Item in File.items {
		let Item = match Item {
			syn::Item::Const(Each) => Each,

			_ => continue,
		};

		match Item.ident.to_string().as_str() {
			"COUNT" => {
				if let syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Int(Value),
					..
				}) = *Item.expr
				{
					Count = Value.base10_parse().ok();
				}
			},

			"DIGEST" => {
				if let syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Str(Value),
					..
				}) = *Item.expr
				{
					Digest = Some(Value.value());
				}
			},

			"ALL" => {
				let Array = match *Item.expr {
					syn::Expr::Reference(Each) => *Each.expr,

					Each => Each,
				};

				if let syn::Expr::Array(Each) = Array {
					let mut Folded:Vec<Vec<String>> = Vec::new();

					for Elem in Each.elems {
						if let syn::Expr::Tuple(Cells) = Elem {
							let mut Row:Vec<String> = Vec::new();

							for Cell in Cells.elems {
								match Cell {
									syn::Expr::Lit(syn::ExprLit {
										lit: syn::Lit::Str(Value),
										..
									}) => Row.push(Value.value()),

									syn::Expr::Lit(syn::ExprLit {
										lit: syn::Lit::Int(Value),
										..
									}) => {
										Row.push(
											Value.base10_digits().to_string(),
										)
									},

									syn::Expr::Lit(syn::ExprLit {
										lit: syn::Lit::Bool(Value),
										..
									}) => Row.push(Value.value.to_string()),

									_ => {
										return Err("fold: ALL holds a cell \
										            that is neither a \
										            string nor an integer"
											.to_string());
									},
								}
							}

							Folded.push(Row);
						}
					}

					Rows = Some(Folded);
				}
			},

			_ => {},
		}
	}

	let Rows = Rows.ok_or("fold: generated text has no ALL array")?;

	let Count = Count.ok_or("fold: generated text has no COUNT")?;

	let Digest = Digest.ok_or("fold: generated text has no DIGEST")?;

	let List =
		Rows.iter().map(|Cells| Cells.join("|")).collect::<Vec<_>>().join("\n");

	let Computed = Projective::File::Digest_Of(&List);

	if Count != Rows.len() {
		return Err(format!(
			"fold: COUNT {Count} does not match {} folded rows",

			Rows.len()
		));
	}

	if Digest != Computed {
		return Err(format!("fold: DIGEST {Digest} does not match {Computed}"));
	}

	Ok((Count, Digest, Rows))
}

/// The settlement receipt as generated Rust: `DIGEST`, `COUNT`, `ALL` of
/// `(File, Rows, Digest)` for every settled registry file.
pub fn Settlement_Registry(
	Files:&[(String, usize, String)],
) -> Result<String, String> {

	let List = Files
		.iter()
		.map(|(File, Count, Digest)| format!("{File}|{Count}|{Digest}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of(&List);

	let Count = Files.len();

	let Pairs:Vec<TokenStream> = Files
		.iter()
		.map(|(File, Rows, Each_Digest)| {
			quote! { (#File, #Rows, #Each_Digest) }
		})
		.collect();

	let Tokens = quote! {
		pub const DIGEST:&str = #Digest;

		pub const COUNT:usize = #Count;

		pub const ALL:&[(&str, usize, &str)] = &[ #(#Pairs),* ];
	};

	Store::Emit::Render(Tokens)
}

/// The settlement receipt as an unexpanded store+walker: `Table!` with the
/// per-file row counts and digests.
pub fn Settlement_Template(
	Files:&[(String, usize, String)],
) -> Result<String, String> {

	let List = Files
		.iter()
		.map(|(File, Count, Digest)| format!("{File}|{Count}|{Digest}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of(&List);

	let mut Text = Hosted::Text::Builder::New();

	Text.Text(&Store::Emit::Table_Header(
		"Settlement",

		"(&str, usize, &str)",

		"None",
	));

	Text.Line("Table! {");

	Text.Line("	Table = Settlement,");

	Text.Line("	Tuple = (&str, usize, &str),");

	Text.Line(&format!("	Digest = {:?},", Digest));

	Text.Line("	Lookup = None,");

	Text.Line("	Rows = [");

	for (File, Count, Each_Digest) in Files {
		Text.Line(&format!(
			"		({:?}, {}usize, {:?}),",

			File, Count, Each_Digest
		));
	}

	Text.Line("	],");

	Text.Line("}");

	Ok(Text.Finish())
}
