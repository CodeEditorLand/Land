//! # Hosted::Remap::Layout: checked dimensions, strides, offset and length
//!
//! ## Contract
//!
//! - `Dims.len() == Strides.len()`.
//! - `Length == product(Dims)` with checked arithmetic; `Offset + Length` must
//!   not overflow.
//! - `Index` checks every coordinate and uses checked multiply/add.
//! - `Permute_Axes` validates a true permutation and copies only dimensions and
//!   strides.
//! - `Is_Affine` is always `true`; layouts are linear address maps.
//!
//! ## Limits
//!
//! - The layout does not own data; `DenseView` binds it to a slice.

/// A checked dense layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Layout {
	Dims: Vec<usize>,

	Strides: Vec<usize>,

	Offset: usize,

	Length: usize,
}

impl Layout {
	/// Builds a layout from explicit dimensions, strides and offset.
	pub fn New(
		Dims: Vec<usize>,

		Strides: Vec<usize>,

		Offset: usize,
	) -> Result<Self, ProjectError> {
		if Dims.len() != Strides.len() {
			return Err(ProjectError::InvalidKey);
		}

		let Length = Product(&Dims)?;

		Offset.checked_add(Length).ok_or(ProjectError::ArithmeticOverflow)?;

		Ok(Self { Dims, Strides, Offset, Length })
	}

	/// Builds a row-major layout with the last axis contiguous.
	pub fn RowMajor(Dims: Vec<usize>) -> Result<Self, ProjectError> {
		let Length = Product(&Dims)?;

		let mut Strides = vec![1usize; Dims.len()];

		if Dims.len() > 1 {
			for Index in (0..Dims.len() - 1).rev() {
				Strides[Index] = Strides[Index + 1]
					.checked_mul(Dims[Index + 1])
					.ok_or(ProjectError::ArithmeticOverflow)?;
			}
		}

		Ok(Self { Dims, Strides, Offset: 0, Length })
	}

	/// Returns the dimensions.
	pub fn Dims(&self) -> &[usize] { &self.Dims }

	/// Returns the strides.
	pub fn Strides(&self) -> &[usize] { &self.Strides }

	/// Returns the base offset.
	pub fn Offset(&self) -> usize { self.Offset }

	/// Returns the number of addressable elements.
	pub fn Length(&self) -> usize { self.Length }

	/// Returns the rank.
	pub fn Rank(&self) -> usize { self.Dims.len() }

	/// Layouts are affine address maps.
	pub fn Is_Affine(&self) -> bool { true }

	/// Converts coordinates into one checked linear index.
	pub fn Index(&self, Coordinates: &[usize]) -> Result<usize, ProjectError> {
		if Coordinates.len() != self.Dims.len() {
			return Err(ProjectError::OutOfBounds);
		}

		let mut Index = self.Offset;

		for Axis in 0..self.Dims.len() {
			let Coordinate = Coordinates[Axis];

			if Coordinate >= self.Dims[Axis] {
				return Err(ProjectError::OutOfBounds);
			}

			let Step = Coordinate
				.checked_mul(self.Strides[Axis])
				.ok_or(ProjectError::ArithmeticOverflow)?;

			Index = Index
				.checked_add(Step)
				.ok_or(ProjectError::ArithmeticOverflow)?;
		}

		let End = self
			.Offset
			.checked_add(self.Length)
			.ok_or(ProjectError::ArithmeticOverflow)?;

		if Index < self.Offset || Index >= End {
			return Err(ProjectError::OutOfBounds);
		}

		Ok(Index)
	}

	/// Permutes dimensions and strides without touching data.
	pub fn Permute_Axes(&self, Order: &[usize]) -> Result<Self, ProjectError> {
		if Order.len() != self.Dims.len() {
			return Err(ProjectError::InvalidKey);
		}

		let mut Seen = vec![false; self.Dims.len()];

		for Axis in Order {
			if *Axis >= self.Dims.len() || Seen[*Axis] {
				return Err(ProjectError::InvalidKey);
			}

			Seen[*Axis] = true;
		}

		let Dims = Order.iter().map(|Axis| self.Dims[*Axis]).collect();

		let Strides = Order.iter().map(|Axis| self.Strides[*Axis]).collect();

		Ok(Self { Dims, Strides, Offset: self.Offset, Length: self.Length })
	}
}

fn Product(Dims: &[usize]) -> Result<usize, ProjectError> {
	let mut Value = 1usize;

	for Dim in Dims {
		Value =
			Value.checked_mul(*Dim).ok_or(ProjectError::ArithmeticOverflow)?;
	}

	Ok(Value)
}

use super::ProjectError::ProjectError;
