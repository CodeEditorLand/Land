//! # Hosted::Remap::BitSwizzle: GF(2)-linear bit maps over `u64`
//!
//! ## Contract
//!
//! - `New` accepts `1 <= width <= 64` and basis masks whose set bits lie inside
//!   `width`; unused masks must be zero. Width `0` or greater than `64` is
//!   refused during construction as `ProjectError::InvalidKey`; a caller that
//!   classifies that construction refusal may name
//!   `RefusalReason::WidthOutOfRange`, which cannot be reached from a
//!   constructed value.
//! - `Project` refuses a source with bits above `width` as `OutOfBounds` and
//!   returns the XOR of `Masks[i]` for every set source bit `i`.
//! - `Is_Affine` is `false`; `Structural_Proof` is `BitSwizzle` only when the
//!   width masks have full GF(2) rank. A rank-deficient basis is
//!   `RankDeficient` with `RepairHint::Widen` (retain the source key as a
//!   residue); `RepairHint::Reduce` is the alternative when colliding values
//!   should be combined.
//!
//! ## Limits
//!
//! - Width is capped at 64; rank uses a stack `[u64; 64]` basis.

/// A GF(2)-linear bit swizzle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BitSwizzle {
	Width:u8,

	Masks:[u64; 64],
}

impl BitSwizzle {
	/// Builds a bit swizzle from basis masks; width `0` or greater than `64`
	/// is `ProjectError::InvalidKey`.
	pub fn New(Width:u8, Masks:[u64; 64]) -> Result<Self, ProjectError> {
		if Width == 0 || Width > 64 {
			return Err(ProjectError::InvalidKey);
		}

		for Index in 0..64 {
			if Index >= Width as usize && Masks[Index] != 0 {
				return Err(ProjectError::InvalidKey);
			}

			if Width < 64 && (Masks[Index] >> Width) != 0 {
				return Err(ProjectError::InvalidKey);
			}
		}

		Ok(Self { Width, Masks })
	}

	/// Returns the active bit width.
	pub fn Width(&self) -> u8 { self.Width }

	/// Returns the basis masks.
	pub fn Masks(&self) -> [u64; 64] { self.Masks }
}

impl RemapDescriptor for BitSwizzle {
	type SourceKey = u64;

	type DestinationKey = u64;

	fn Project(&self, Source:&u64) -> Result<u64, ProjectError> {
		if self.Width < 64 && (*Source >> self.Width) != 0 {
			return Err(ProjectError::OutOfBounds);
		}

		let mut Out = 0u64;

		for Index in 0..self.Width as usize {
			if ((*Source >> Index) & 1) == 1 {
				Out ^= self.Masks[Index];
			}
		}

		Ok(Out)
	}

	fn Is_Affine(&self) -> bool { false }
}

impl StructuralInjectivity for BitSwizzle {
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		if Rank(&self.Masks, self.Width as usize) == self.Width as usize {
			Ok(StructuralProof::BitSwizzle)
		} else {
			Err(Refusal::New(
				RefusalReason::RankDeficient,
				RepairHint::Widen,
			))
		}
	}
}

fn Rank(Masks:&[u64; 64], Width:usize) -> usize {
	let mut Basis = [0u64; 64];

	let mut Count = 0usize;

	for Index in 0..Width {
		let mut Value = Masks[Index];

		for Bit in (0..64).rev() {
			if ((Value >> Bit) & 1) == 0 {
				continue;
			}

			if Basis[Bit] == 0 {
				Basis[Bit] = Value;

				Count += 1;

				break;
			}

			Value ^= Basis[Bit];
		}
	}

	Count
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RefusalReason::RefusalReason,
	RemapDescriptor::RemapDescriptor,
	RepairHint::RepairHint,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
