//! # Syntactic::TypeScript::Rewrite::Edits: edits collected from one parse

/// Edits collected while walking one parsed source.
pub struct RewriteEdits<'a> {
	/// The source revision the spans belong to.
	pub Source: &'a str,

	/// The edits in collection order; `Apply` sorts them by span.
	pub Items: Vec<Edit>,
}

impl<'a> RewriteEdits<'a> {
	/// Start an empty edit set for one source revision.
	pub fn New(Source: &'a str) -> Self { Self { Source, Items: Vec::new() } }

	/// Replace one parsed span with already-emitted replacement text.
	///
	/// # Errors
	///
	/// Returns `Fault::Refusal` when the span is invalid for this source.
	pub fn Replace(
		&mut self,

		Span: Span,

		Replacement: impl Into<String>,
	) -> Result<(), Fault> {
		let Item = Edit::New(
			self.Source,
			Span.start as usize,
			Span.end as usize,
			Replacement,
		)
		.map_err(Fault::Refusal)?;

		self.Items.push(Item);

		Ok(())
	}

	/// Remove one parsed span.
	///
	/// # Errors
	///
	/// Returns `Fault::Refusal` when the span is invalid for this source.
	pub fn Remove(&mut self, Span: Span) -> Result<(), Fault> {
		self.Replace(Span, String::new())
	}

	/// Insert emitted text at one byte offset.
	///
	/// # Errors
	///
	/// Returns `Fault::Refusal` when the offset is outside the source or splits
	/// a UTF-8 code point.
	pub fn Insert(
		&mut self,

		At: usize,

		Text: impl Into<String>,
	) -> Result<(), Fault> {
		let Item =
			Edit::New(self.Source, At, At, Text).map_err(Fault::Refusal)?;

		self.Items.push(Item);

		Ok(())
	}

	/// Apply all collected edits through the shared validated patch engine.
	///
	/// # Errors
	///
	/// Returns `Fault::Refusal` when the set overlaps, inserts ambiguously,
	/// drifts or overflows.
	pub fn Apply(self) -> Result<String, Fault> {
		Patch::Fn::Fn(self.Source, &self.Items).map_err(Fault::Refusal)
	}
}

use oxc_span::Span;

use crate::{
	Text::Patch::{self, Edit::PatchEdit as Edit},
	TypeScript::Rewrite::Fault::RewriteFaultEnum as Fault,
};
