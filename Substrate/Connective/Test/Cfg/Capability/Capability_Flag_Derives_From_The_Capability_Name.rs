//! # Connective::Test::Cfg::Capability_Flag_Derives_From_The_Capability_Name: capability flag derives from the capability name

#[test]
fn Fn() {
	assert_eq!(
		Compositional::Cfg::Capability::Capability_Feature::Fn("Window"),
		"window"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Capability_Feature::Fn("CommandRelay"),
		"command_relay"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Capability_Feature::Fn(
			"DocumentService"
		),
		"document_service"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Capability_Flag::Fn("Window"),
		"land_cap_window"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Capability_Flag::Fn("CommandRelay"),
		"land_cap_command_relay"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Capability_Flag::Fn("DocumentService"),
		"land_cap_document_service"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Feature_From_Flag::Fn(
			"land_cap_window"
		),
		"window"
	);

	assert_eq!(
		Compositional::Cfg::Capability::Feature_From_Flag::Fn("feature"),
		"feature"
	);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
