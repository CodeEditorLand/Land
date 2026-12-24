//! # Eliminate::Transform::Analyze::Count::Block_Shadows: whether a block shadows

/// Whether any statement re-declares `Target`.
pub fn Fn(Stmts:&[Stmt], Target:&str) -> bool {
	Stmts
		.iter()
		.any(|Statement| super::IsTopLevelShadow::Fn(Statement, Target))
}

use syn::Stmt;
