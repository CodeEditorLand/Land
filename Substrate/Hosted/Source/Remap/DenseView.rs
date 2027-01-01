//! # Hosted::Remap::DenseView: a borrowed slice with a checked layout
//!
//! ## Contract
//!
//! - `New` binds a slice only when `Offset + Length <= Data.len()`.
//! - `Get` returns a reference tied to the borrowed slice, never to the view
//!   borrow; every coordinate is checked.
//! - `Permute_Axes` returns a view with the same data and a permuted layout,
//!   copying no elements.
//!
//! ## Limits
//!
//! - The view is read-only; mutation requires the caller's own mutable slice.

/// A borrowed dense view.
#[derive(Clone, Debug)]
pub struct DenseView<'a, T> {
	Data: &'a [T],

	Layout: Layout,
}

impl<'a, T> DenseView<'a, T> {
	/// Binds data to a layout when the whole span is in bounds.
	pub fn New(Data: &'a [T], Layout: Layout) -> Result<Self, ProjectError> {
		let End = Layout
			.Offset()
			.checked_add(Layout.Length())
			.ok_or(ProjectError::ArithmeticOverflow)?;

		if End > Data.len() {
			return Err(ProjectError::OutOfBounds);
		}

		Ok(Self { Data, Layout })
	}

	/// Returns the bound layout.
	pub fn Layout(&self) -> &Layout { &self.Layout }

	/// Returns the number of addressable elements.
	pub fn Len(&self) -> usize { self.Layout.Length() }

	/// Whether the layout addresses zero elements.
	pub fn Is_Empty(&self) -> bool { self.Layout.Length() == 0 }

	/// Reads one element by checked coordinates.
	pub fn Get(&self, Coordinates: &[usize]) -> Result<&'a T, ProjectError> {
		let Index = self.Layout.Index(Coordinates)?;

		let Data: &'a [T] = self.Data;

		Data.get(Index).ok_or(ProjectError::OutOfBounds)
	}

	/// Permutes axes without copying data.
	pub fn Permute_Axes(&self, Order: &[usize]) -> Result<Self, ProjectError> {
		Ok(Self { Data: self.Data, Layout: self.Layout.Permute_Axes(Order)? })
	}
}

use super::{Layout::Layout, ProjectError::ProjectError};
