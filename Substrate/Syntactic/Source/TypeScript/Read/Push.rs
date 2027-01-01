//! # Syntactic::TypeScript::Read::Push: Push

/// Record one item.
pub(in crate::TypeScript) fn Fn(
	Into:&mut Vec<Summary::Item::SummaryItemRow>,

	Kind:&str,

	Name:String,
) {

	Into.push(Summary::Item::New(Kind.to_string(), Name));
}

use oxc_allocator::Allocator;

use oxc_ast::ast::{Declaration, Statement};

use oxc_span::SourceType as OxcSourceType;

use crate::Summary;
