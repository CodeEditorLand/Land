//! # Evidential::Test::Round::Message: the message standard refuses drift

/// `Check`, `Code` and `ID` accept the standard forms and refuse drift.
#[test]
fn Fn() {

	assert!(Check::Fn("the graph has a cycle").is_ok());

	assert!(Check::Fn("").is_err());

	assert!(Check::Fn("two\nlines").is_err());

	assert!(Check::Fn("ends with a period.").is_err());

	assert!(Check::Fn("FATAL: broke").is_err());

	assert!(Check::Fn("Cannot read file.").is_err());

	assert!(Code::Fn("Land.Maintain.Graph.Cycle").is_ok());

	assert!(Code::Fn("Other.Maintain.Cycle").is_err());

	assert!(Code::Fn("Land..Cycle").is_err());

	assert!(ID::Fn("graph-cycle").is_ok());

	assert!(ID::Fn("Graph_Cycle").is_err());

	assert!(ID::Fn("-graph").is_err());
}

use Evidential::Message::{Check, Code, ID};
