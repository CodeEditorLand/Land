//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Check: whether a host version satisfies one primitive comparison

pub(in crate::ExtensionCompatibility::Range) fn Fn(Prim: Prim, Host: Range_Version) -> bool {
	match Prim {
		Prim::Ge(Each) => Host >= Each,

		Prim::Gt(Each) => Host > Each,

		Prim::Le(Each) => Host <= Each,

		Prim::Lt(Each) => Host < Each,

		Prim::Eq(Each) => Host == Each,
	}
}

use super::Prim::Enum as Prim;
use super::Range_Version::Struct as Range_Version;
