//! # LibraryStore::Derived::View: BBTreeMap-backed read model over derived rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Type, String>` MUST read every derived kind once
//!   and index it as kind -> key -> row in `BBTreeMap`s.
//! - `From_Rows(<Rows>) -> Type` MUST build the same view from already-typed
//!   rows without touching redb (pure in-memory extraction).
//! - `Rows(<Kind>)` MUST return sorted rows; `Get(<Kind>, <Key>)` returns one
//!   row; `Index(<Kind>, <Column>)` returns a sorted multimap from index key to
//!   rows, one entry per scalar value or per text-list item.
//!
//! ## Limits
//!
//! - The view is a snapshot; it does not follow later commits.
//! - Building the view holds every row of every kind in memory.

/// A typed in-memory view: kind -> key -> row.
pub struct DerivedViewType {
	Rows: BBTreeMap<
		Kind::DerivedKindEnum,
		BBTreeMap<String, Row::DerivedRowType>,
	>,
}

/// Read every derived kind into one BBTreeMap-backed view.
pub fn Fn(Store: &Path) -> Result<DerivedViewType, String> {
	Ok(From_Rows(&super::Read::All::Fn(Store)?))
}

/// Build a view from typed rows, without touching redb.
pub fn From_Rows(Rows: &[Row::DerivedRowType]) -> DerivedViewType {
	let mut Index: BBTreeMap<
		Kind::DerivedKindEnum,
		BBTreeMap<String, Row::DerivedRowType>,
	> = BBTreeMap::new();

	for Row in Rows {
		Index.entry(Row.Kind).or_default().insert(Row.Key.clone(), Row.clone());
	}

	DerivedViewType { Rows: Index }
}

impl DerivedViewType {
	/// Every row of one kind, sorted by key.
	pub fn Rows(
		&self,

		Kind: Kind::DerivedKindEnum,
	) -> Vec<&Row::DerivedRowType> {
		self.Rows
			.get(&Kind)
			.map(|Each| Each.values().collect())
			.unwrap_or_default()
	}

	/// One row by kind and key.
	pub fn Get(
		&self,

		Kind: Kind::DerivedKindEnum,

		Key: &str,
	) -> Option<&Row::DerivedRowType> {
		self.Rows.get(&Kind).and_then(|Each| Each.get(Key))
	}

	/// How many rows one kind holds.
	pub fn Len(&self, Kind: Kind::DerivedKindEnum) -> usize {
		self.Rows.get(&Kind).map(|Each| Each.len()).unwrap_or(0)
	}

	/// Whether the view holds no rows at all.
	pub fn Is_Empty(&self) -> bool { self.Rows.is_empty() }

	/// The kinds that hold at least one row, in stable kind order.
	pub fn Kinds(&self) -> Vec<Kind::DerivedKindEnum> {
		self.Rows.keys().copied().collect()
	}

	/// One sorted multimap from column index key to rows.
	pub fn Index(
		&self,

		Kind: Kind::DerivedKindEnum,

		Column: &str,
	) -> BBTreeMap<String, Vec<&Row::DerivedRowType>> {
		let mut Out: BBTreeMap<String, Vec<&Row::DerivedRowType>> =
			BBTreeMap::new();

		for Row in self.Rows(Kind) {
			for Each in &Row.Values {
				if Each.Name != Column {
					continue;
				}

				for Key in Value::Index_Keys(&Each.Value) {
					Out.entry(Key).or_default().push(Row);
				}
			}
		}

		Out
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::{Kind, Row, Value};
