//! # Tabular::Test::Select::Support::Row: a fixture `(id, group)` row pair for select tests

pub fn Fn(ID: &str, Group: &str) -> (String, String) {
	(String::from(ID), String::from(Group))
}

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};
