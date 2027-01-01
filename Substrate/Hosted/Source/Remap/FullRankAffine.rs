//! # Hosted::Remap::FullRankAffine: checked full-rank integer affine maps
//!
//! ## Contract
//!
//! - `New` accepts only a non-empty matrix with non-zero determinant; otherwise
//!   `InvalidKey` (or `ArithmeticOverflow` if the determinant check overflows).
//! - `Project` computes `A * k + b` with checked arithmetic and returns
//!   `ArithmeticOverflow` when the result leaves `i64`.
//! - `Is_Affine` is `true`; `Structural_Proof` is `FullRankAffine`.
//!
//! ## Limits
//!
//! - Determinants use fraction-free elimination over `i128`; extremely large
//!   matrices can overflow the determinant check.

/// A full-rank integer affine map over fixed-size vectors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FullRankAffine<const N: usize> {
	Matrix: [[i64; N]; N],

	Offset: [i64; N],
}

impl<const N: usize> FullRankAffine<N> {
	/// Builds `A * k + b` when `A` has full column rank.
	pub fn New(
		Matrix: [[i64; N]; N],

		Offset: [i64; N],
	) -> Result<Self, ProjectError> {
		if N == 0 {
			return Err(ProjectError::InvalidKey);
		}

		let Determinant =
			Determinant(&Matrix).ok_or(ProjectError::ArithmeticOverflow)?;

		if Determinant == 0 {
			return Err(ProjectError::InvalidKey);
		}

		Ok(Self { Matrix, Offset })
	}
}

impl<const N: usize> RemapDescriptor for FullRankAffine<N> {
	type SourceKey = [i64; N];

	type DestinationKey = [i64; N];

	fn Project(&self, Source: &[i64; N]) -> Result<[i64; N], ProjectError> {
		let mut Out = [0i64; N];

		for Row in 0..N {
			let mut Sum = self.Offset[Row] as i128;

			for Column in 0..N {
				let Product = (self.Matrix[Row][Column] as i128)
					.checked_mul(Source[Column] as i128)
					.ok_or(ProjectError::ArithmeticOverflow)?;

				Sum = Sum
					.checked_add(Product)
					.ok_or(ProjectError::ArithmeticOverflow)?;
			}

			Out[Row] = i64::try_from(Sum)
				.map_err(|_| ProjectError::ArithmeticOverflow)?;
		}

		Ok(Out)
	}

	fn Is_Affine(&self) -> bool { true }
}

impl<const N: usize> StructuralInjectivity for FullRankAffine<N> {
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::FullRankAffine)
	}
}

fn Determinant<const N: usize>(Matrix: &[[i64; N]; N]) -> Option<i128> {
	if N == 0 {
		return Some(1);
	}

	let mut Values = [[0i128; N]; N];

	for Row in 0..N {
		for Column in 0..N {
			Values[Row][Column] = Matrix[Row][Column] as i128;
		}
	}

	let mut Sign: i128 = 1;

	let mut Previous: i128 = 1;

	for Pivot in 0..N.saturating_sub(1) {
		let mut Row = Pivot;

		while Row < N && Values[Row][Pivot] == 0 {
			Row += 1;
		}

		if Row == N {
			return Some(0);
		}

		if Row != Pivot {
			let Temp = Values[Row];

			Values[Row] = Values[Pivot];

			Values[Pivot] = Temp;

			Sign = -Sign;
		}

		let Pivot_Value = Values[Pivot][Pivot];

		for Row_Index in (Pivot + 1)..N {
			for Column in (Pivot + 1)..N {
				let Left =
					Values[Row_Index][Column].checked_mul(Pivot_Value)?;

				let Right = Values[Row_Index][Pivot]
					.checked_mul(Values[Pivot][Column])?;

				let Numerator = Left.checked_sub(Right)?;

				Values[Row_Index][Column] = Numerator / Previous;
			}
		}

		Previous = Pivot_Value;
	}

	Sign.checked_mul(Values[N - 1][N - 1])
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
