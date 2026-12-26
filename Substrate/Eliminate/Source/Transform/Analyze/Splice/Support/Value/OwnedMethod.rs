//! # Eliminate::Transform::Analyze::Splice::Support::Value::OwnedMethod: methods whose result is owned

/// Methods whose result is owned, never a borrow of the receiver.
pub(in super::super::super) fn Fn(Name:&str) -> bool {

	matches!(
		Name,

		"unwrap_or"
			| "unwrap_or_default"
			| "unwrap_or_else"
			| "map"
			| "map_err"
			| "and_then"
			| "or"
			| "or_else"
			| "collect"
			| "to_string"
			| "to_owned"
			| "clone"
			| "len"
			| "is_empty"
			| "to_lowercase"
			| "to_uppercase"
			| "join"
			| "find_map"
			| "filter"
			| "filter_map"
	)
}
