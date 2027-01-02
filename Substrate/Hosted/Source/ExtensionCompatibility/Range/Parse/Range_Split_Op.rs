//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Split_Op: split one operator prefix from a range token

pub(super) fn Fn(Token: &str) -> (&str, &str) {
	for Op in [">=", "<=", "==", ">", "<", "=", "^", "~"] {
		if let Some(Rest) = Token.strip_prefix(Op) {
			return (Op, Rest);
		}
	}

	("", Token)
}
