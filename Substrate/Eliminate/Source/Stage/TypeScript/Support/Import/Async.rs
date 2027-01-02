//! # Eliminate::Stage::TypeScript::Support::Import::Async: the return type wrap for a promoted function
//!
//! ## Contract
//!
//! - `ReturnWrap(Source:&str, ReturnType:Option<&TSTypeAnnotation>) -> Option<(usize, usize, String)>`:
//!   the edit replacing the annotated type `T` with `Promise<T>` unless it is
//!   already `Promise<...>` (through optional parentheses); `None` when there is
//!   no annotation or it is already a `Promise`.
//!
//! ## Limits
//!
//! - Recognises only the unqualified `Promise` identifier; a qualified alias or
//!   a custom thenable is wrapped as a plain type.

/// The return type edit that makes a promoted function return a Promise.
pub(in crate::Stage::TypeScript) fn ReturnWrap(
	Source: &str,

	ReturnType: Option<&TSTypeAnnotation<'_>>,
) -> Option<(usize, usize, String)> {
	let Annotation = ReturnType?;

	match IsPromise(&Annotation.type_annotation) {
		true => None,

		false => {
			let Span = Annotation.type_annotation.span();

			let Text = Source.get(Span.start as usize..Span.end as usize)?;

			Some((
				Span.start as usize,
				Span.end as usize,
				format!("Promise<{Text}>"),
			))
		},
	}
}

/// Whether a type annotation already names `Promise`.
fn IsPromise(Type: &TSType<'_>) -> bool {
	match Type {
		TSType::TSTypeReference(Reference) => {
			match &Reference.type_name {
				TSTypeName::IdentifierReference(Name) => {
					Name.name == "Promise"
				},

				_ => false,
			}
		},

		TSType::TSParenthesizedType(Parenthesized) => {
			IsPromise(&Parenthesized.type_annotation)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{TSType, TSTypeAnnotation, TSTypeName},
	GetSpan,
};
