//! # LibraryStore::Build::Emit::Cfg_Flags_From: cfg flags from rails and subscriptions: one check-cfg per `Cfg` subscription and a `rustc-cfg` for every subscribed rail that is `On`

/// Cfg flags from rails and subscriptions: one check-cfg per `Cfg` subscription
/// and a `rustc-cfg` for every subscribed rail that is `On`.
pub fn Fn(
	Rails: &[crate::Flow::Rail::Type],

	Subscriptions: &[crate::Projection::Subscription::Type],
) -> String {
	let mut Declared = Compositional::Cfg::Cfg::CfgCfg::New();

	let mut Provided = Compositional::Cfg::Cfg::CfgCfg::New();

	for Subscription in Subscriptions {
		if Subscription.Consumer != "Cfg" || Subscription.Detail.is_empty() {
			continue;
		}

		Declared.Flag(&Subscription.Detail);

		if Rails
			.iter()
			.any(|Each| Each.ID == Subscription.Rail && Each.State == "On")
		{
			Provided.Flag(&Subscription.Detail);
		}
	}

	Render_Cfg::Fn(&Declared, &Provided)
}

use super::*;
