//! # Evidential::Field::Single_Line: whether a field is already one line

/// Whether `Value` contains no tab, newline or carriage return.
pub fn Fn(Value:&str) -> bool {

	!Value.chars().any(|Each| matches!(Each, '\t' | '\n' | '\r'))
}
