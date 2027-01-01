//! # Carrier::Ontology::Migration::Modules::CommonCore: Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections) module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by
//!   Element/Common (core Notice/Surface/Ontology + TS Container/Ontology
//!   projections); each row records the file path, its inline module names and
//!   the shared namespace classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Element/Common/Configuration/Source/NoticeSupport.rs";

const P1: &str = "Element/Common/Configuration/Source/Surface/Channel.rs";

const P2: &str = "Element/Common/Configuration/Source/Surface/Gap.rs";

const P3: &str = "Element/Common/Configuration/Source/Surface/Mapping.rs";

const P4: &str = "Element/Common/Configuration/Source/Surface/State.rs";

const P5: &str =
	"Element/Common/Configuration/Source/Surface/TypeShape/Description.rs";

const P6: &str =
	"Element/Common/Configuration/Source/Surface/TypeShape/Fact.rs";

const P7: &str = "Element/Common/Configuration/Source/Surface/TypeShape.rs";

const P8: &str = "Element/Common/Configuration/Source/Surface/Validate.rs";

const P9: &str = "Element/Common/Configuration/Source/Surface.rs";

const P10: &str = "Element/Common/Configuration/Source/Notice.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &[
			"NoticeAbilityKind",
			"NoticeAuthorityKind",
			"NoticeLayoutKind",
			"NoticePatternKind",
			"NoticeStoreKind",
			"NoticeViewKind",
			"NoticeWireKind",
			"Test",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1,

		Modules: &[
			"ChannelAck",
			"ChannelBackpressure",
			"ChannelCodec",
			"ChannelDirection",
			"ChannelDispatch",
			"ChannelFilter",
			"ChannelPolicy",
			"ChannelRetention",
			"ChannelScope",
			"ChannelSubscriber",
			"ChannelTable",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P2,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P3,

		Modules: &[
			"Direction",
			"EffectPolicy",
			"Guard",
			"Owner",
			"ReplyPolicy",
			"SessionScope",
			"Surface",
			"Tier",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P4,

		Modules: &["Implementation", "Lifecycle", "Verification"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P5,

		Modules: &["CoreType", "ShapeDescriptionKind"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P6,

		Modules: &["Extract", "Map", "ShapeCategory"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P7,

		Modules: &[
			"DeclarationKind",
			"MemberKind",
			"Optionality",
			"Parse",
			"TypeKind",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P8,

		Modules: &["Conform"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P9,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P10,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
];
