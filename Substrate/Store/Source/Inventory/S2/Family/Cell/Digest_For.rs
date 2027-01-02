//! # LibraryStore::Inventory::S2::Family::Cell::Digest_For: digest the cell row fields: cell, parent, token, kind, family, ref, level and face

pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.Cell,
		&Each.Parent,
		&Each.Token,
		&Each.Kind,
		&Each.Family,
		&Each.Ref,
		&Each.Level.to_string(),
		&Each.Face.to_string(),
	])
}

use super::*;
