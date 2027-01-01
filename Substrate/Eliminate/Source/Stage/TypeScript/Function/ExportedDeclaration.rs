//! # Eliminate::Stage::TypeScript::Function::ExportedDeclaration: whether the declaration is exported

/// Whether the declaration at `Span` is preceded by `export` or
/// `export default`: oxc's parent chain for an exported function declaration
/// does not reach the export declaration, so the text before the span decides.
pub(in crate::Stage::TypeScript) fn Fn(Source: &str, Span: Span) -> bool {
	let Head = Source.get(..Span.start as usize).unwrap_or("");

	let Trimmed = Head.trim_end();

	Trimmed.ends_with("export") || Trimmed.ends_with("export default")
}

use Syntactic::TypeScript::Oxc::Span;
