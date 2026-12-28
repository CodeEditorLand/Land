//! # Eliminate::Transform::Analyze::Splice::BorrowMethod: methods that only borrow their receiver

/// Methods that only borrow their receiver (`&self`): reading, cloning or
/// allocating, never consuming or mutating it.
///
/// Used where a method call on a protected name must leave the name alive:
/// `PureMethod::Fn` also lists consuming methods (`unwrap`, `into_iter`, `map`)
/// and `&mut self` methods (`as_mut`), which are safe inside an initialiser's
/// own chain but move or mutate the base when they sit in an intervening
/// statement.
pub(in crate::Transform::Analyze) fn Fn(Name:&str) -> bool {

	matches!(
		Name,

		"to_string"
			| "to_owned"
			| "clone"
			| "as_str"
			| "as_ref"
			| "as_deref"
			| "len"
			| "is_empty"
			| "get"
			| "first"
			| "last"
			| "iter"
			| "contains"
			| "starts_with"
			| "ends_with"
			| "trim"
			| "trim_start"
			| "trim_end"
			| "split"
			| "splitn"
			| "split_whitespace"
			| "rsplit"
			| "replace"
			| "join"
			| "to_lowercase"
			| "to_uppercase"
			| "is_some"
			| "is_none"
			| "is_ok"
			| "is_err"
			| "as_slice"
			| "as_bytes"
			| "as_path"
			| "as_os_str"
			| "chars"
			| "bytes"
			| "lines"
			| "to_vec"
			| "to_path_buf"
			| "keys"
			| "values"
	)
}
