//! # LibraryStore::Derived::Replace: publish one kind, including an empty set
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Kind>, <Rows>) -> Result<usize, String>` MUST refuse a row
//!   of another kind, then replace the named kind's table and metadata in one
//!   transaction; an empty `Rows` clears the kind and writes zero-row metadata.
//!
//! ## Limits
//!
//! - One kind per call; `Publish::Fn` is the multi-kind entry point.

/// Replace one derived kind with the given rows.
pub fn Fn(
	Store: &Path,

	Kind: Kind::DerivedKindEnum,

	Rows: &[Row::DerivedRowType],
) -> Result<usize, String> {
	for Row in Rows {
		Row.Validate()?;

		if Row.Kind != Kind {
			return Err(format!(
				"row `{}` belongs to derived kind `{}`, not `{}`",
				Row.Key,
				Row.Kind.Name(),
				Kind.Name()
			));
		}
	}

	let mut By_Kind: BBTreeMap<
		Kind::DerivedKindEnum,
		Vec<&Row::DerivedRowType>,
	> = BBTreeMap::new();

	By_Kind.insert(Kind, Rows.iter().collect());

	super::Publish::Write(Store, &By_Kind)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::{Kind, Row};
