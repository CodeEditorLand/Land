//! # Eliminate::Transform::Analyze::Live::Collect::PushName: add a name once

/// Add `Name` to `Out` once.
pub(in crate::Transform::Analyze::Live) fn Fn(
	Name: &str,

	Out: &mut Vec<String>,
) {
	match Out.iter().any(|Each| Each == Name) {
		true => {},

		false => Out.push(Name.to_string()),
	}
}
