//! # Tabular::Test::Select::Support::Row

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};

pub fn Fn(ID:&str, Group:&str) -> (String, String) {
	(String::from(ID), String::from(Group))
}
