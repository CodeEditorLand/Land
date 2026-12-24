//! # Syntactic::TypeScript::Read::Push: Push

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_span::SourceType as OxcSourceType;

use crate::Summary as Summary;

/// Record one item.
pub(in crate::TypeScript) fn Fn(Into:&mut Vec<Summary::Item::Struct>, Kind:&str, Name:String) {
	Into.push(Summary::Item::Struct { Kind:Kind.to_string(), Name });
}
