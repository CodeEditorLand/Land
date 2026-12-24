//! # Evidential::Field::Clean: fold the characters that break a line

/// Fold the characters that would break the one-line record.
pub fn Fn(Value:&str) -> String {
	Value.replace(['\t', '\n', '\r'], " ")
}
