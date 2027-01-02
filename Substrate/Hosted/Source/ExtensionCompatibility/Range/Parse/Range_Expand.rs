//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Expand: expand one npm range operator into primitive comparisons

pub(super) fn Fn(
	Op: &str,

	Parts: &[Option<u64>],

	Out: &mut Vec<Prim>,
) -> Option<()> {
	let Some(Major) = Parts.first().copied().flatten() else {
		return match Op {
			"" | "=" | "==" | ">=" | "<=" | "^" | "~" => Some(()),

			_ => None,
		};
	};

	let Minor = Parts.get(1).copied().flatten();

	let Patch = Parts.get(2).copied().flatten();

	let Base = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0),

		Patch: Patch.unwrap_or(0),
	};

	let Next_Major =
		Range_Version { Major: Major.saturating_add(1), Minor: 0, Patch: 0 };

	let Next_Minor = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0).saturating_add(1),

		Patch: 0,
	};

	let Next_Patch = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0),

		Patch: Patch.unwrap_or(0).saturating_add(1),
	};

	match Op {
		"" | "=" | "==" => {
			match (Minor, Patch) {
				(_, Some(_)) => Out.push(Prim::Eq(Base)),

				(Some(_), None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		">=" => {
			Out.push(Prim::Ge(Base));
		},

		"<" => {
			Out.push(Prim::Lt(Base));
		},

		">" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Gt(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Ge(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Next_Major));
				},
			}
		},

		"<=" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		"^" => {
			Out.push(Prim::Ge(Base));

			Out.push(Prim::Lt(match Major > 0 {
				true => Next_Major,

				false => {
					match (Minor, Patch) {
						(Some(0), Some(_)) => Next_Patch,

						(Some(0), None) => {
							Range_Version { Major: 0, Minor: 1, Patch: 0 }
						},

						(Some(_), _) => Next_Minor,

						(None, _) => {
							Range_Version { Major: 1, Minor: 0, Patch: 0 }
						},
					}
				},
			}));
		},

		"~" => {
			Out.push(Prim::Ge(Base));

			match Minor {
				Some(_) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				None => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		_ => return None,
	}

	Some(())
}

use super::Prim::Enum as Prim;
use super::Range_Version::Struct as Range_Version;
