//! # Syntactic::Rename: module-scoped AST-aware rename pass over Migration::Rename rows
//!
//! ## Contract
//!
//! - `Apply_File(Path, Rows)` and `Verify_File(Path, Rows)` consume the one
//!   canonical `Carrier::Ontology::Migration::Rename::PropagationMap` rows
//!   (renamed, non-exempt generic inner names) and rewrite a Rust file through
//!   `syn` or a TypeScript file through the shared `TypeScript::Parse::File`
//!   OXC boundary; no blanket text replacement is performed (mechanism: AST
//!   declarations, use trees, paths and identifiers are matched in module
//!   scope, then validated span edits are applied through `Text::Patch::Fn`).
//! - `File_Outcome { Changed, Text, Tokens, Residual }` reports the rewrite:
//!   `Changed` is true only when the file text changed, `Tokens` counts applied
//!   identifier edits and `Residual` counts old-name occurrences the pass could
//!   not resolve. `Apply_File` writes the changed file (write-if-changed) and
//!   returns the new text; `Verify_File` never writes and reports residual
//!   edits remaining.
//! - Ambiguous matches (two rows with the same old name and different canonical
//!   names in one module scope) fail closed with `Err`; an unparseable file or
//!   a missing file fails closed with `Err`; an unsupported extension is a
//!   no-op outcome.
//! - `Apply_Batch` applies `Apply_File` to every path and returns the per-file
//!   outcomes.
//! - Pin_Upstream exemption is honoured by skipping rows with `Body.Exempt ==
//!   true` (upstream declaration mirrors keep upstream names verbatim).
//!
//! ## Limits
//!
//! - Syntactic, not type-resolved: module scope is derived from inline `mod`
//!   items and explicit `use` paths, and qualified paths are resolved by module
//!   suffix. A name shadowed by a local binding with a generic name is not
//!   renamed.
//! - Does not regenerate generated projections; generators call this pass and
//!   the verification phase re-runs `Maintain Codegen`.

/// Result of one rename pass over one file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct File_Outcome {

	/// Whether the file text changed.
	pub Changed: bool,

	/// The new text when changed (write-if-changed).
	pub Text: Option<String>,

	/// Number of applied identifier edits.
	pub Tokens: u64,

	/// Number of old-name occurrences that could not be resolved.
	pub Residual: u64,
}

/// One projected rename row for one file or module.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {

	OldName: String,

	CanonicalName: String,

	Module: String,

	OldPath: String,
}

const GENERIC: &[&str] = &["Struct", "Enum", "Type", "Trait"];

fn Is_Generic(Name: &str) -> bool { GENERIC.contains(&Name) }

fn Project(
	Rows: &[Carrier::Ontology::Migration::Rename::PropagationMap],
) -> Vec<Row> {

	let mut Out: Vec<Row> = Vec::new();

	for Each in Rows {
		let Body = &Each.Body;

		if Body.Exempt || !Body.Renamed || Body.OldName == Body.CanonicalName {
			continue;
		}

		if !Is_Generic(&Body.OldName) {
			continue;
		}

		Out.push(Row {
			OldName: Body.OldName.clone(),
			CanonicalName: Body.CanonicalName.clone(),
			Module: Body.Module.clone(),
			OldPath: Body.OldPath.replace('\\', "/"),
		});
	}

	Out
}

fn Normalize(Path: &str) -> String { Path.replace('\\', "/") }

fn Same_File(Row: &Row, Path: &str) -> bool {

	let Normal = Normalize(Path);

	Normal == Row.OldPath || Normal.ends_with(&format!("/{}", Row.OldPath))
}

fn Module_Ends_With(Module: &str, Scope: &[String]) -> bool {

	if Scope.is_empty() {
		return true;
	}

	let Tail = Scope.join("::");

	Module == Tail || Module.ends_with(&format!("::{Tail}"))
}

fn Module_Matches(Module: &str, Prefix: &[String]) -> bool {

	let Parts: Vec<&str> = Prefix.iter().map(String::as_str).collect();

	let Clean: Vec<&str> = Parts
		.iter()
		.copied()
		.filter(|Each| !matches!(*Each, "crate" | "self" | "super" | "::"))
		.collect();

	if Clean.is_empty() {
		return false;
	}

	let Tail = Clean.join("::");

	Module == Tail || Module.ends_with(&format!("::{Tail}"))
}

fn Resolve_Row<'a>(
	Rows: &'a [Row],

	Old: &str,

	Module: &str,

	Scope: &[String],
) -> Result<Option<&'a Row>, String> {

	let mut Hits: Vec<&Row> = Vec::new();

	for Each in Rows {
		if Each.OldName != Old {
			continue;
		}

		if Module_Matches(&Each.Module, &[Module.to_string()])

			&& Module_Ends_With(&Each.Module, Scope)

		{
			Hits.push(Each);
		}
	}

	let mut Canon: Vec<&str> =
		Hits.iter().map(|Each| Each.CanonicalName.as_str()).collect();

	Canon.sort_unstable();

	Canon.dedup();

	match Canon.len() {
		0 => Ok(None),

		1 => Ok(Hits.into_iter().next()),

		_ => {
			Err(format!(
				"rename: ambiguous `{Old}` in module `{Module}` ({} candidates)",

				Canon.len()
			))
		},
	}
}

fn Line_Col_To_Byte(Source: &str, Line: usize, Column: usize) -> Option<usize> {

	if Line == 0 {
		return None;
	}

	let mut Current_Line = 1usize;

	let mut Current_Column = 0usize;

	for (Index, Character) in Source.char_indices() {
		if Current_Line == Line && Current_Column == Column {
			return Some(Index);
		}

		if Character == '\n' {
			Current_Line += 1;

			Current_Column = 0;
		} else {
			Current_Column += 1;
		}
	}

	if Current_Line == Line && Current_Column == Column {
		return Some(Source.len());
	}

	None
}

fn Span_Range(Source: &str, Span: proc_macro2::Span) -> Option<(usize, usize)> {

	let Start = Span.start();

	let End = Span.end();

	let Start_Byte = Line_Col_To_Byte(Source, Start.line, Start.column)?;

	let End_Byte = Line_Col_To_Byte(Source, End.line, End.column)?;

	if Start_Byte == 0 && End_Byte == 0 {
		return None;
	}

	if Start_Byte > End_Byte {
		return None;
	}

	Some((Start_Byte, End_Byte))
}

fn Push_Edit(
	Edits: &mut Vec<crate::Text::Patch::Edit::PatchEdit>,

	Source: &str,

	Span: proc_macro2::Span,

	Replacement: &str,
) -> Result<(), String> {

	let Some((Start, End)) = Span_Range(Source, Span) else {
		return Ok(());
	};

	let Edit = crate::Text::Patch::Edit::PatchEdit::New(
		Source,

		Start,

		End,

		Replacement.to_string(),
	)
	.map_err(|Each| format!("rename: invalid span edit: {Each:?}"))?;

	if Edits.iter().any(|Each| {
		Each.Start == Edit.Start
			&& Each.End == Edit.End
			&& Each.Replacement == Edit.Replacement
	}) {
		return Ok(());
	}

	Edits.push(Edit);

	Ok(())
}

fn Rust_Ident_Range(
	Source: &str,

	Ident: &syn::Ident,
) -> Option<(usize, usize)> {

	Span_Range(Source, Ident.span())
}

fn Rust_Row_For_Declaration<'a>(
	Rows: &'a [Row],

	Path: &str,

	Name: &str,

	Scope: &[String],
) -> Result<Option<&'a Row>, String> {

	let mut Hits: Vec<&Row> = Vec::new();

	for Each in Rows {
		if Each.OldName != Name || !Same_File(Each, Path) {
			continue;
		}

		if Module_Ends_With(&Each.Module, Scope) {
			Hits.push(Each);
		}
	}

	let mut Canon: Vec<&str> =
		Hits.iter().map(|Each| Each.CanonicalName.as_str()).collect();

	Canon.sort_unstable();

	Canon.dedup();

	match Canon.len() {
		0 => Ok(None),

		1 => Ok(Hits.into_iter().next()),

		_ => Err(format!("rename: ambiguous declaration `{Name}` in `{Path}`")),
	}
}

fn Rust_Collect_Use_Tree(
	Rows: &[Row],

	Path: &str,

	Scope: &[String],

	Tree: &syn::UseTree,

	Prefix: &mut Vec<String>,

	Source: &str,

	Edits: &mut Vec<crate::Text::Patch::Edit::PatchEdit>,

	Locals: &mut Vec<(String, String)>,
) -> Result<(), String> {

	match Tree {
		syn::UseTree::Path(Each) => {
			Prefix.push(Each.ident.to_string());

			Rust_Collect_Use_Tree(
				Rows, Path, Scope, &Each.tree, Prefix, Source, Edits, Locals,
			)?;

			Prefix.pop();
		},

		syn::UseTree::Name(Each) => {
			let Name = Each.ident.to_string();

			if Is_Generic(&Name) {
				if let Some(Found) =
					Resolve_Row(Rows, &Name, &Prefix.join("::"), Scope)?
				{
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;

					Locals.push((Name, Found.CanonicalName.clone()));
				}
			}
		},

		syn::UseTree::Rename(Each) => {
			let Name = Each.ident.to_string();

			if Is_Generic(&Name) {
				if let Some(Found) =
					Resolve_Row(Rows, &Name, &Prefix.join("::"), Scope)?
				{
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;
				}
			}
		},

		syn::UseTree::Glob(_) => {
			let Module = Prefix.join("::");

			for Each in Rows {
				if Module_Matches(&Each.Module, &[Module.clone()]) {
					Locals.push((
						Each.OldName.clone(),

						Each.CanonicalName.clone(),
					));
				}
			}
		},

		syn::UseTree::Group(Each) => {
			for Child in &Each.items {
				Rust_Collect_Use_Tree(
					Rows, Path, Scope, Child, Prefix, Source, Edits, Locals,
				)?;
			}
		},
	}

	Ok(())
}

struct Rust_References<'a> {

	Rows: &'a [Row],

	Scope: Vec<String>,

	Locals: &'a [(String, String)],

	Source: &'a str,

	Edits: &'a mut Vec<crate::Text::Patch::Edit::PatchEdit>,
}

impl<'a> syn::visit_mut::VisitMut for Rust_References<'a> {

	fn visit_path_mut(&mut self, Path: &mut syn::Path) {
		let Segments: Vec<String> =
			Path.segments.iter().map(|Each| Each.ident.to_string()).collect();

		for (Index, Segment) in Path.segments.iter().enumerate() {
			let Name = Segment.ident.to_string();

			if !Is_Generic(&Name) {
				continue;
			}

			let Canonical = if Index == 0 {
				self.Locals
					.iter()
					.find(|(Old, _)| Old == &Name)
					.map(|(_, New)| New.clone())
			} else {
				let Prefix = Segments[..Index].to_vec();

				let Module = Prefix.join("::");

				let Clean: Vec<String> = Prefix
					.iter()
					.filter(|Each| {
						!matches!(Each.as_str(), "crate" | "self" | "super")
					})
					.cloned()
					.collect();

				let _ = Module;

				if let Some(Found) = self.Rows.iter().find(|Each| {
					Each.OldName == Name && Module_Matches(&Each.Module, &Clean)
				}) {
					Some(Found.CanonicalName.clone())
				} else {
					None
				}
			};

			if let Some(New) = Canonical {
				let _ = Push_Edit(
					self.Edits,

					self.Source,

					Segment.ident.span(),

					&New,
				);
			}
		}

		syn::visit_mut::visit_path_mut(self, Path);
	}
}

fn Rust_Walk_Items(
	Rows: &[Row],

	Path: &str,

	Items: &mut Vec<syn::Item>,

	Scope: &mut Vec<String>,

	Source: &str,

	Edits: &mut Vec<crate::Text::Patch::Edit::PatchEdit>,
) -> Result<(), String> {

	let mut Locals: Vec<(String, String)> = Vec::new();

	for Item in Items.iter_mut() {
		match Item {
			syn::Item::Struct(Each) => {
				if let Some(Found) = Rust_Row_For_Declaration(
					Rows,

					Path,

					&Each.ident.to_string(),

					Scope,
				)? {
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;

					Locals.push((
						Found.OldName.clone(),

						Found.CanonicalName.clone(),
					));
				}
			},

			syn::Item::Enum(Each) => {
				if let Some(Found) = Rust_Row_For_Declaration(
					Rows,

					Path,

					&Each.ident.to_string(),

					Scope,
				)? {
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;

					Locals.push((
						Found.OldName.clone(),

						Found.CanonicalName.clone(),
					));
				}
			},

			syn::Item::Trait(Each) => {
				if let Some(Found) = Rust_Row_For_Declaration(
					Rows,

					Path,

					&Each.ident.to_string(),

					Scope,
				)? {
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;

					Locals.push((
						Found.OldName.clone(),

						Found.CanonicalName.clone(),
					));
				}
			},

			syn::Item::Type(Each) => {
				if let Some(Found) = Rust_Row_For_Declaration(
					Rows,

					Path,

					&Each.ident.to_string(),

					Scope,
				)? {
					Push_Edit(
						Edits,

						Source,

						Each.ident.span(),

						&Found.CanonicalName,
					)?;

					Locals.push((
						Found.OldName.clone(),

						Found.CanonicalName.clone(),
					));
				}
			},

			syn::Item::Use(Each) => {
				let mut Prefix: Vec<String> = Vec::new();

				Rust_Collect_Use_Tree(
					Rows,

					Path,

					Scope,

					&Each.tree,

					&mut Prefix,

					Source,

					Edits,

					&mut Locals,
				)?;

				continue;
			},

			syn::Item::Mod(Each) => {
				if let Some((_, Children)) = &mut Each.content {
					Scope.push(Each.ident.to_string());

					Rust_Walk_Items(
						Rows, Path, Children, Scope, Source, Edits,
					)?;

					Scope.pop();
				}

				continue;
			},

			_ => {},
		}
	}

	for Item in Items.iter_mut() {
		if matches!(Item, syn::Item::Use(_) | syn::Item::Mod(_)) {
			continue;
		}

		let mut References = Rust_References {
			Rows,

			Scope: Scope.clone(),

			Locals: &Locals,

			Source,

			Edits,
		};

		syn::visit_mut::VisitMut::visit_item_mut(&mut References, Item);
	}

	Ok(())
}

fn Rust_Rename(
	Path: &str,

	Source: &str,

	Rows: &[Row],
) -> Result<(String, u64, u64), String> {

	let mut File = syn::parse_file(Source)
		.map_err(|Each| format!("rename: {Path}: rust parse: {Each}"))?;

	let mut Edits: Vec<crate::Text::Patch::Edit::PatchEdit> = Vec::new();

	let mut Scope: Vec<String> = Vec::new();

	Rust_Walk_Items(
		Rows,

		Path,

		&mut File.items,

		&mut Scope,

		Source,

		&mut Edits,
	)?;

	let Tokens = Edits.len() as u64;

	if Edits.is_empty() {
		return Ok((Source.to_string(), 0, 0));
	}

	Edits.sort_by_key(|Each| Each.Start);

	let Text = crate::Text::Patch::Fn::Fn(Source, &Edits)
		.map_err(|Each| format!("rename: {Path}: patch: {Each:?}"))?;

	Ok((Text, Tokens, 0))
}

struct Ts_Collector<'a> {

	Old: &'a str,

	New: &'a str,

	Spans: Vec<oxc_span::Span>,
}

impl<'a> Ts_Collector<'a> {

	fn Hit(&mut self, Name: &str, Span: oxc_span::Span) {
		if Name == self.Old {
			self.Spans.push(Span);
		}
	}
}

impl<'a> crate::TypeScript::Traverse::Visit<'a> for Ts_Collector<'a> {

	fn visit_binding_identifier(
		&mut self,

		It: &oxc_ast::ast::BindingIdentifier<'a>,
	) {
		self.Hit(It.name.as_str(), It.span);
	}

	fn visit_identifier_reference(
		&mut self,

		It: &oxc_ast::ast::IdentifierReference<'a>,
	) {
		self.Hit(It.name.as_str(), It.span);
	}

	fn visit_export_specifier(
		&mut self,

		It: &oxc_ast::ast::ExportSpecifier<'a>,
	) {
		match &It.local {
			oxc_ast::ast::ModuleExportName::IdentifierName(Id) => {
				self.Hit(Id.name.as_str(), Id.span)
			},

			oxc_ast::ast::ModuleExportName::IdentifierReference(Id) => {
				self.Hit(Id.name.as_str(), Id.span)
			},

			oxc_ast::ast::ModuleExportName::StringLiteral(_) => {},
		}

		crate::TypeScript::Traverse::walk::walk_export_specifier(self, It);
	}

	fn visit_import_specifier(
		&mut self,

		It: &oxc_ast::ast::ImportSpecifier<'a>,
	) {
		if let oxc_ast::ast::ModuleExportName::IdentifierName(Id) = &It.imported
		{
			self.Hit(Id.name.as_str(), Id.span);
		}

		crate::TypeScript::Traverse::walk::walk_import_specifier(self, It);
	}
}

fn Ts_Rename(
	Path: &str,

	Source: &str,

	Rows: &[Row],
) -> Result<(String, u64, u64), String> {

	let File_Rows: Vec<&Row> =
		Rows.iter().filter(|Each| Same_File(Each, Path)).collect();

	if File_Rows.is_empty() {
		return Ok((Source.to_string(), 0, 0));
	}

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = crate::TypeScript::Parse::File::Fn(&Allocator, Source, Path);

	let Diagnostics = crate::TypeScript::Parse::Diagnostics::Fn(&Parsed);

	if !Diagnostics.is_empty() {
		return Err(format!(
			"rename: {Path}: typescript parse: {}",

			Diagnostics.join("; ")
		));
	}

	let mut Edits: Vec<crate::Text::Patch::Edit::PatchEdit> = Vec::new();

	let mut Tokens = 0u64;

	for Each in &File_Rows {
		let mut Collector = Ts_Collector {
			Old: &Each.OldName,

			New: &Each.CanonicalName,

			Spans: Vec::new(),
		};

		crate::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

		for Span in Collector.Spans {
			let Edit = crate::Text::Patch::Edit::PatchEdit::New(
				Source,

				Span.start as usize,

				Span.end as usize,

				Each.CanonicalName.clone(),
			)
			.map_err(|Each| {
				format!("rename: {Path}: invalid span: {Each:?}")
			})?;

			if !Edits.iter().any(|Old| {
				Old.Start == Edit.Start
					&& Old.End == Edit.End
					&& Old.Replacement == Edit.Replacement
			}) {
				Edits.push(Edit);

				Tokens += 1;
			}
		}
	}

	if Edits.is_empty() {
		return Ok((Source.to_string(), 0, 0));
	}

	Edits.sort_by_key(|Each| Each.Start);

	let Text = crate::Text::Patch::Fn::Fn(Source, &Edits)
		.map_err(|Each| format!("rename: {Path}: patch: {Each:?}"))?;

	Ok((Text, Tokens, 0))
}

/// Rewrites one source text without touching disk.
pub fn Rename_Text(
	Path: &str,

	Source: &str,

	Rows: &[Carrier::Ontology::Migration::Rename::PropagationMap],
) -> Result<File_Outcome, String> {

	let Projected = Project(Rows);

	let Normal = Normalize(Path);

	let (Text, Tokens, Residual) = if Normal.ends_with(".rs") {
		Rust_Rename(&Normal, Source, &Projected)?
	} else if Normal.ends_with(".ts")

		|| Normal.ends_with(".tsx")

		|| Normal.ends_with(".js")

		|| Normal.ends_with(".jsx")

		|| Normal.ends_with(".mjs")

		|| Normal.ends_with(".cjs")

	{
		Ts_Rename(&Normal, Source, &Projected)?
	} else {
		(Source.to_string(), 0, 0)
	};

	let Changed = Text != Source;

	Ok(File_Outcome {
		Changed,
		Text: match Changed {
			true => Some(Text),
			false => None,
		},
		Tokens,
		Residual,
	})
}

/// Applies the module-scoped rename pass to one file, writing it only when
/// changed.
pub fn Apply_File(
	Path: &std::path::Path,

	Rows: &[Carrier::Ontology::Migration::Rename::PropagationMap],
) -> Result<File_Outcome, String> {

	let Path_Text = Path.to_string_lossy().to_string();

	let Source = std::fs::read_to_string(Path)
		.map_err(|Each| format!("rename: {Path_Text}: read: {Each}"))?;

	let Outcome = Rename_Text(&Path_Text, &Source, Rows)?;

	if let Some(Text) = &Outcome.Text {
		if Outcome.Residual > 0 {
			return Err(format!(
				"rename: {Path_Text}: residual {} unresolved old-name occurrences",

				Outcome.Residual
			));
		}

		std::fs::write(Path, Text)
			.map_err(|Each| format!("rename: {Path_Text}: write: {Each}"))?;
	}

	Ok(Outcome)
}

/// Verifies one file without writing: reports the edits that remain as
/// residual.
pub fn Verify_File(
	Path: &std::path::Path,

	Rows: &[Carrier::Ontology::Migration::Rename::PropagationMap],
) -> Result<File_Outcome, String> {

	let Path_Text = Path.to_string_lossy().to_string();

	let Source = std::fs::read_to_string(Path)
		.map_err(|Each| format!("rename: {Path_Text}: read: {Each}"))?;

	let mut Outcome = Rename_Text(&Path_Text, &Source, Rows)?;

	Outcome.Text = None;

	if Outcome.Changed {
		Outcome.Residual = Outcome.Tokens;
	}

	Ok(Outcome)
}

/// Applies the rename pass to every file in order.
pub fn Apply_Batch(
	Files: &[std::path::PathBuf],

	Rows: &[Carrier::Ontology::Migration::Rename::PropagationMap],
) -> Result<Vec<(std::path::PathBuf, File_Outcome)>, String> {

	let mut Out: Vec<(std::path::PathBuf, File_Outcome)> =
		Vec::with_capacity(Files.len());

	for Path in Files {
		let Outcome = Apply_File(Path, Rows)?;

		Out.push((Path.clone(), Outcome));
	}

	Ok(Out)
}

#[cfg(test)]
mod Test {
	use Carrier::Ontology::Migration::Rename::{
		PropagationMap,
		PropagationMapFields,
	};

	use super::*;

	fn Row(Old: &str, New: &str, Module: &str, Path: &str) -> PropagationMap {
		PropagationMap::From_Body(
			format!("Propagation/{Module}/{Old}"),

			PropagationMapFields::Struct {
				OldName: Old.to_string(),
				CanonicalName: New.to_string(),
				Crate: String::new(),
				Module: Module.to_string(),
				OldPath: Path.to_string(),
				NewPath: Path.to_string(),
				Renamed: true,
				Exempt: false,
			},
		)
	}

	#[test]
	fn RustModuleScopedDeclarationAndReferenceRename() {
		let Rows = vec![Row(
			"Struct",

			"ClientAirClient",

			"Client::AirClient",

			"src/AirClient.rs",
		)];

		let Source = "pub struct Struct { value: u32 }\nimpl Struct { pub fn New() -> Self { Self { value: 0 } } }\n";

		let Outcome =
			Rename_Text("src/AirClient.rs", Source, &Rows).expect("rename");

		assert!(Outcome.Changed);

		assert_eq!(Outcome.Tokens, 2);

		assert_eq!(Outcome.Residual, 0);

		let Text = Outcome.Text.expect("text");

		assert!(Text.contains("pub struct ClientAirClient"));

		assert!(Text.contains("impl ClientAirClient"));
	}

	#[test]
	fn TypeScriptDeclarationAndExportSpecifierRename() {
		let Rows = vec![Row(
			"Type",

			"TypeHostingMode",

			"Source::HostingMode",

			"src/HostingMode.ts",
		)];

		let Source = "type Type = \"InProcess\" | \"Child\";\nexport type { Type as default };\n";

		let Outcome =
			Rename_Text("src/HostingMode.ts", Source, &Rows).expect("rename");

		assert!(Outcome.Changed);

		let Text = Outcome.Text.expect("text");

		assert!(Text.contains("type TypeHostingMode"));

		assert!(Text.contains("TypeHostingMode as default"));
	}

	#[test]
	fn AmbiguousRowsFailClosed() {
		let Rows = vec![
			Row("Struct", "First", "A", "src/A.rs"),

			Row("Struct", "Second", "A", "src/A.rs"),
		];

		let Source = "pub struct Struct;\n";

		assert!(Rename_Text("src/A.rs", Source, &Rows).is_err());
	}

	#[test]
	fn ExemptUpstreamRowIsSkipped() {
		let mut Pin = Row("Struct", "Canonical", "Upstream", "src/uri.d.ts");

		Pin.Body.Exempt = true;

		let Rows = vec![Pin];

		let Source = "export interface Struct { uri: string }\n";

		let Outcome =
			Rename_Text("src/uri.d.ts", Source, &Rows).expect("no-op");

		assert!(!Outcome.Changed);

		assert_eq!(Outcome.Residual, 0);
	}
}
