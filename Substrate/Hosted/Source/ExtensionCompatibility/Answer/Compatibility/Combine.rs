//! # Hosted::ExtensionCompatibility::Answer::Compatibility::Combine: combine two answers and concatenate refusal reasons

impl super::Enum {
	/// Combine two answers, concatenating their refusal reasons.
	pub fn Combine(self, Other: Self) -> Self {
		match (self, Other) {
			(Self::Compatible, Self::Compatible) => Self::Compatible,

			(Self::Refused(mut Left), Self::Refused(Right)) => {
				Left.extend(Right);

				Self::Refused(Left)
			},

			(Self::Refused(Left), Self::Compatible) => Self::Refused(Left),

			(Self::Compatible, Self::Refused(Right)) => Self::Refused(Right),
		}
	}
}
