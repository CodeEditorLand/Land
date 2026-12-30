//! # Eliminate::Stage::TypeScript::Binding::Exported: whether the read is an export name

/// Whether the read is the name an export exports rather than an ordinary
/// read: splicing the initialiser into `export { X }` or `export default X`
/// rewrites it into invalid syntax (`export { 1 }`). A read inside an
/// exported declaration's initialiser (`export const Y = X`) is ordinary.
pub(in crate::Stage::TypeScript) fn Fn(Nodes:&AstNodes, ID:NodeId) -> bool {

	matches!(
		Nodes.parent_kind(ID),

		AstKind::ExportSpecifier(_) | AstKind::ExportDefaultDeclaration(_)
	)
}

use Syntactic::TypeScript::Oxc::{
	Ast::AstKind,
	Semantic::{AstNodes, NodeId},
};
