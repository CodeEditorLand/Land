//! # Carrier::Ontology::Migration::Manifest::Rest: Element/Rest declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Rest.
//! - Rows are typed `MigrationEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::Entry::{
	DeclarationKind,
	DeclarationOrigin,
	FieldChange,
	FieldTransitionRow,
	MigrationEntry,
};

const P0: &str = "Element/Rest/Configuration/Build/Cache/Tests.rs";

const P1: &str = "Element/Rest/Configuration/Build/Cache.rs";

const P2: &str = "Element/Rest/Configuration/Source/Apply/Configured.rs";

const P3: &str = "Element/Rest/Configuration/Source/Apply/Policy.rs";

const P4: &str = "Element/Rest/Configuration/Source/Apply/Refusal.rs";

const P5: &str = "Element/Rest/Configuration/Source/Apply/Report.rs";

const P6: &str = "Element/Rest/Configuration/Source/Artifact/Copy/Step.rs";

const P7: &str =
	"Element/Rest/Configuration/Source/Artifact/Model/Candidate.rs";

const P8: &str = "Element/Rest/Configuration/Source/Artifact/Model/Outcome.rs";

const P9: &str = "Element/Rest/Configuration/Source/Boundary/Summary.rs";

const P10: &str = "Element/Rest/Configuration/Source/Bundle/Builder/Emit/Whole/Concatenate.rs";

const P11: &str = "Element/Rest/Configuration/Source/Bundle/Builder.rs";

const P12: &str = "Element/Rest/Configuration/Source/Bundle/Entry.rs";

const P13: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Asset.rs";

const P14: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Inputs.rs";

const P15: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Manifest.rs";

const P16: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Producer.rs";

const P17: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Request.rs";

const P18: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Runtime.rs";

const P19: &str = "Element/Rest/Configuration/Source/Bundle/Mode.rs";

const P20: &str = "Element/Rest/Configuration/Source/Bundle/Outcome.rs";

const P21: &str = "Element/Rest/Configuration/Source/Bundle/Rolldown.rs";

const P22: &str =
	"Element/Rest/Configuration/Source/Bundle/Workbench/Variant.rs";

const P23: &str = "Element/Rest/Configuration/Source/Bundler/Cache/Tests.rs";

const P24: &str = "Element/Rest/Configuration/Source/Bundler/Cache.rs";

const P25: &str = "Element/Rest/Configuration/Source/Bundler/Options.rs";

const P26: &str = "Element/Rest/Configuration/Source/CLI/Parser/Registry.rs";

const P27: &str = "Element/Rest/Configuration/Source/CLI/Parser/Root.rs";

const P28: &str = "Element/Rest/Configuration/Source/CLI/Parser/Verb.rs";

const P29: &str = "Element/Rest/Configuration/Source/CLI/Path/Entry.rs";

const P30: &str = "Element/Rest/Configuration/Source/CLI/Path/Options.rs";

const P31: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Bundle.rs";

const P32: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Compile.rs";

const P33: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Live.rs";

const P34: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Mount.rs";

const P35: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Kind.rs";

const P36: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline.rs";

const P37: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Session/Server.rs";

const P38: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Session/State.rs";

const P39: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Root/Package.rs";

const P40: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch.rs";

const P41: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/WorkbenchBundle.rs";

const P42: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/SidePass.rs";

const P43: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/SidePassCache.rs";

const P44: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/Stage.rs";

const P45: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Diagnostic.rs";

const P46: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Failure.rs";

const P47: &str = "Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Rebase/Context.rs";

const P48: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Summary.rs";

const P49: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Actual.rs";

const P50: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Poll.rs";

const P51: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Rebuild.rs";

const P52: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Scope.rs";

const P53: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch.rs";

const P54: &str = "Element/Rest/Configuration/Source/Compiler/Metric.rs";

const P55: &str = "Element/Rest/Configuration/Source/Compiler/Output/Emit.rs";

const P56: &str =
	"Element/Rest/Configuration/Source/Compiler/Stage/Generate.rs";

const P57: &str = "Element/Rest/Configuration/Source/Compiler.rs";

const P58: &str =
	"Element/Rest/Configuration/Source/Configuration/ModuleFormat.rs";

const P59: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Compile.rs";

const P60: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Compiler.rs";

const P61: &str = "Element/Rest/Configuration/Source/Configuration/Request/Effective/Model/Declared.rs";

const P62: &str = "Element/Rest/Configuration/Source/Configuration/Request/Effective/Model/Effective.rs";

const P63: &str = "Element/Rest/Configuration/Source/Configuration/Request/Effective/Model/Origin.rs";

const P64: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Profile.rs";

const P65: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Bundle.rs";

const P66: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Generate.rs";

const P67: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/NLS.rs";

const P68: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Parse.rs";

const P69: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Transform.rs";

const P70: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Worker.rs";

const P71: &str =
	"Element/Rest/Configuration/Source/Configure/EditContext/Collector.rs";

const P72: &str =
	"Element/Rest/Configuration/Source/Configure/EditContext/Edit.rs";

const P73: &str = "Element/Rest/Configuration/Source/Configure/Selection.rs";

const P74: &str = "Element/Rest/Configuration/Source/Configure/Subject.rs";

const P75: &str =
	"Element/Rest/Configuration/Source/Configure/Terminal/Finder.rs";

const P76: &str =
	"Element/Rest/Configuration/Source/Coordinate/SourceByteOffset.rs";

const P77: &str = "Element/Rest/Configuration/Source/Coordinate/UTF16Offset.rs";

const P78: &str = "Element/Rest/Configuration/Source/Define/Folding/Const.rs";

const P79: &str = "Element/Rest/Configuration/Source/Define/Folding/Folder.rs";

const P80: &str =
	"Element/Rest/Configuration/Source/Define/Rewriting/Replacer.rs";

const P81: &str = "Element/Rest/Configuration/Source/Define/Rule.rs";

const P82: &str = "Element/Rest/Configuration/Source/Disable/Liveness.rs";

const P83: &str = "Element/Rest/Configuration/Source/Disable/Outcome.rs";

const P84: &str = "Element/Rest/Configuration/Source/Disable/Selection.rs";

const P85: &str = "Element/Rest/Configuration/Source/Disable/Subject.rs";

const P86: &str = "Element/Rest/Configuration/Source/Exclude/BuiltIn.rs";

const P87: &str = "Element/Rest/Configuration/Source/Exclude/Exclusion.rs";

const P88: &str = "Element/Rest/Configuration/Source/Exclude/Kind.rs";

const P89: &str = "Element/Rest/Configuration/Source/Expose/Accessor/Report.rs";

const P90: &str = "Element/Rest/Configuration/Source/Expose/Patch/Anchors.rs";

const P91: &str = "Element/Rest/Configuration/Source/Expose/Patch/Outcome.rs";

const P92: &str = "Element/Rest/Configuration/Source/Extension/Builtin/Fn.rs";

const P93: &str =
	"Element/Rest/Configuration/Source/Extension/Builtin/Mode/Enum.rs";

const P94: &str = "Element/Rest/Configuration/Source/Extension/Builtin/Pin.rs";

const P95: &str =
	"Element/Rest/Configuration/Source/Extension/Catalog/Outcome.rs";

const P96: &str =
	"Element/Rest/Configuration/Source/Extension/Compile/Esm_Syntax.rs";

const P97: &str =
	"Element/Rest/Configuration/Source/Extension/Compile/Incremental.rs";

const P98: &str =
	"Element/Rest/Configuration/Source/Extension/Compile/Tests.rs";

const P99: &str = "Element/Rest/Configuration/Source/Extension/Compile.rs";

const P100: &str =
	"Element/Rest/Configuration/Source/Extension/Manifest/Found.rs";

const P101: &str =
	"Element/Rest/Configuration/Source/Extension/Packages/Incremental.rs";

const P102: &str =
	"Element/Rest/Configuration/Source/Extension/Packages/Tests.rs";

const P103: &str =
	"Element/Rest/Configuration/Source/Extension/Webview/Schema.rs";

const P104: &str = "Element/Rest/Configuration/Source/Extension/Webview.rs";

const P105: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Collector.rs";

const P106: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Extract/Index.rs";

const P107: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Helper/Helpers.rs";

const P108: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Helper/Site.rs";

const P109: &str = "Element/Rest/Configuration/Source/Fact/Analysis/Match/Helper/Site_Collector.rs";

const P110: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Hit.rs";

const P111: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Mine/Collector.rs";

const P112: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Mine/Hit.rs";

const P113: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Commands/Collector.rs";

const P114: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Conditions/Collector.rs";

const P115: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Schemas/Collector.rs";

const P116: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Services/Names_Collector.rs";

const P117: &str = "Element/Rest/Configuration/Source/Fact/Family.rs";

const P118: &str = "Element/Rest/Configuration/Source/Fact/Manifest.rs";

const P119: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Consts/Collector.rs";

const P120: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Enums/Collector.rs";

const P121: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Events/Collector.rs";

const P122: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Menus/Collector.rs";

const P123: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Menus/Fields.rs";

const P124: &str =
	"Element/Rest/Configuration/Source/Fact/Member/StateFamilies/Collector.rs";

const P125: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Garbage_Collect.rs";

const P126: &str = "Element/Rest/Configuration/Source/Fact/Scan/Cache/Index.rs";

const P127: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Migration.rs";

const P128: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Record.rs";

const P129: &str = "Element/Rest/Configuration/Source/Fact/Scan/Cache/Store.rs";

const P130: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Contract/Change.rs";

const P131: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Contract/Cursor.rs";

const P132: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Contract/Receipt.rs";

const P133: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Contract/Revision.rs";

const P134: &str = "Element/Rest/Configuration/Source/Fact/Scan/History/Contract/TimelineRow.rs";

const P135: &str = "Element/Rest/Configuration/Source/Fact/Scan/Merge.rs";

const P136: &str = "Element/Rest/Configuration/Source/Fact/Scan/Outcome.rs";

const P137: &str = "Element/Rest/Configuration/Source/Fact/Scan/Partial.rs";

const P138: &str = "Element/Rest/Configuration/Source/Fact/Scan/Run/Source.rs";

const P139: &str = "Element/Rest/Configuration/Source/Fact/Scan/Run/With.rs";

const P140: &str = "Element/Rest/Configuration/Source/Fact/Scan/Symbols.rs";

const P141: &str = "Element/Rest/Configuration/Source/Fact/Stage.rs";

const P142: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/ChannelCall/Collector.rs";

const P143: &str = "Element/Rest/Configuration/Source/Fact/Surface/IPCRendererUse/Collector.rs";

const P144: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/VSCodeAPI/Collector.rs";

const P145: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Compatibility.rs";

const P146: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Constants/Row.rs";

const P147: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs";

const P148: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs";

const P149: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Source.rs";

const P150: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Symbols.rs";

const P151: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Classify.rs";

const P152: &str = "Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Contract/Row.rs";

const P153: &str = "Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Contract/WireRow.rs";

const P154: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Fn.rs";

const P155: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Parity.rs";

const P156: &str = "Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Syntax/Delegates.rs";

const P157: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Identity.rs";

const P158: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Schema.rs";

const P159: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Fn.rs";

const P160: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs";

const P161: &str = "Element/Rest/Configuration/Source/Flavor.rs";

const P162: &str = "Element/Rest/Configuration/Source/Hoist/Outcome.rs";

const P163: &str = "Element/Rest/Configuration/Source/Identity/ModuleID.rs";

const P164: &str = "Element/Rest/Configuration/Source/Identity/OperationID.rs";

const P165: &str = "Element/Rest/Configuration/Source/Identity/ResourceID.rs";

const P166: &str = "Element/Rest/Configuration/Source/Identity/Snapshot.rs";

const P167: &str = "Element/Rest/Configuration/Source/Identity/Space.rs";

const P168: &str = "Element/Rest/Configuration/Source/Identity/SymbolID.rs";

const P169: &str =
	"Element/Rest/Configuration/Source/Inline/Runtime/decorate.ts";

const P170: &str =
	"Element/Rest/Configuration/Source/Inline/Runtime/decorateMetadata.ts";

const P171: &str =
	"Element/Rest/Configuration/Source/Inline/Runtime/decorateParam.ts";

const P172: &str =
	"Element/Rest/Configuration/Source/Inline/Runtime/usingCtx.ts";

const P173: &str = "Element/Rest/Configuration/Source/Insert/Outcome.rs";

const P174: &str = "Element/Rest/Configuration/Source/Layout.rs";

const P175: &str = "Element/Rest/Configuration/Source/Mangle/Collector.rs";

const P176: &str = "Element/Rest/Configuration/Source/Mangle/Fn.rs";

const P177: &str = "Element/Rest/Configuration/Source/Modules/Installed.rs";

const P178: &str = "Element/Rest/Configuration/Source/Modules/Manifest.rs";

const P179: &str = "Element/Rest/Configuration/Source/Modules/Package.rs";

const P180: &str = "Element/Rest/Configuration/Source/Modules/Place.rs";

const P181: &str = "Element/Rest/Configuration/Source/NLS/Bundle.rs";

const P182: &str = "Element/Rest/Configuration/Source/NLS/Entry.rs";

const P183: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Contract/Key.rs";

const P184: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Contract/Module.rs";

const P185: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Keys.rs";

const P186: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Messages_Keys.rs";

const P187: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Module_Keys.rs";

const P188: &str =
	"Element/Rest/Configuration/Source/NLS/Replace/Contract/Hit.rs";

const P189: &str =
	"Element/Rest/Configuration/Source/NLS/Replace/Rewrite/Collector.rs";

const P190: &str = "Element/Rest/Configuration/Source/Plan/ID.rs";

const P191: &str = "Element/Rest/Configuration/Source/Plan/Pass.rs";

const P192: &str = "Element/Rest/Configuration/Source/Plan/Refusal.rs";

const P193: &str = "Element/Rest/Configuration/Source/Plan/Set.rs";

const P194: &str = "Element/Rest/Configuration/Source/Policy/Decision.rs";

const P195: &str = "Element/Rest/Configuration/Source/Policy/Grant.rs";

const P196: &str = "Element/Rest/Configuration/Source/Policy/Schema.rs";

const P197: &str = "Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Contract/Found.rs";

const P198: &str = "Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Visit/Collector.rs";

const P199: &str =
	"Element/Rest/Configuration/Source/Reach/Explore/Topology/Graph.rs";

const P200: &str =
	"Element/Rest/Configuration/Source/Reach/Support/Collector.rs";

const P201: &str = "Element/Rest/Configuration/Source/Realize/Context.rs";

const P202: &str = "Element/Rest/Configuration/Source/Realize/Outcome.rs";

const P203: &str = "Element/Rest/Configuration/Source/Receipt/Receipt.rs";

const P204: &str =
	"Element/Rest/Configuration/Source/Replace/Literal/Outcome.rs";

const P205: &str = "Element/Rest/Configuration/Source/Replace/Literal/Rule.rs";

const P206: &str =
	"Element/Rest/Configuration/Source/Replace/Package/PackageRoot.rs";

const P207: &str =
	"Element/Rest/Configuration/Source/Rewrite/Ast/Method_Span.rs";

const P208: &str =
	"Element/Rest/Configuration/Source/Rewrite/Ast/Placeholder.rs";

const P209: &str =
	"Element/Rest/Configuration/Source/Rewrite/Builtin/Scanner.ts";

const P210: &str =
	"Element/Rest/Configuration/Source/Rewrite/Contract/Outcome.rs";

const P211: &str =
	"Element/Rest/Configuration/Source/Rewrite/Contract/Placement.rs";

const P212: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Asset/Files.rs";

const P213: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Asset/Report.rs";

const P214: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Builtin/Result/Report.rs";

const P215: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/ExtHostAPIBinding/Report.rs";

const P216: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Filesystem.rs";

const P217: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Icon/Report.rs";

const P218: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Search/Files.rs";

const P219: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Search/Report.rs";

const P220: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Static/Report.rs";

const P221: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Telemetry/Files.rs";

const P222: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Telemetry/Report.rs";

const P223: &str =
	"Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts";

const P224: &str =
	"Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts";

const P225: &str =
	"Element/Rest/Configuration/Source/Rewrite/Polyfill/Process.ts";

const P226: &str =
	"Element/Rest/Configuration/Source/Rewrite/Polyfill/Tauri.ts";

const P227: &str =
	"Element/Rest/Configuration/Source/Rewrite/Polyfill/Telemetry.ts";

const P228: &str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/DisableLazyPaint.ts";

const P229: &str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/EagerIdleValue.ts";

const P230: &str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/EagerLifecyclePhase.ts";

const P231: &str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/TelemetryConsentOff.ts";

const P232: &str =
	"Element/Rest/Configuration/Source/Rewrite/Program/Terminal/Body.ts";

const P233: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Loader/Collector.rs";

const P234: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/SecretStorage.rs";

const P235: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Worker/Workers.rs";

const P236: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Drag/Selectors.rs";

const P237: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract/Asset.rs";

const P238: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract/Entry.rs";

const P239: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract/Refusal.rs";

const P240: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract/Report.rs";

const P241: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract/Sheet.rs";

const P242: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table/Schema.rs";

const P243: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Effect.rs";

const P244: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Find.rs";

const P245: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Outcome.rs";

const P246: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Place.rs";

const P247: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Step.rs";

const P248: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Match/Matcher.rs";

const P249: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Render/Fill_Scripts.rs";

const P250: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Terminal/Effect.rs";

const P251: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Apply/Patch_Sandbox_Element.rs";

const P252: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Contract/Effect.rs";

const P253: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/ServiceWorker/Patch_Service_Worker.rs";

const P254: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/ServiceWorker/Step.rs";

const P255: &str = "Element/Rest/Configuration/Source/Schema/API.rs";

const P256: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Interface_Collector.rs";

const P257: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Languages_Collector.rs";

const P258: &str =
	"Element/Rest/Configuration/Source/Schema/Fixture/Build/Type_References.rs";

const P259: &str = "Element/Rest/Configuration/Source/Schema/Inventory/Dts.rs";

const P260: &str = "Element/Rest/Configuration/Source/Schema/Inventory/Parse/Proxy_Collector.rs";

const P261: &str =
	"Element/Rest/Configuration/Source/Schema/Inventory/Protocol.rs";

const P262: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Parse/Protocol_Collector.rs";

const P263: &str =
	"Element/Rest/Configuration/Source/Schema/Protocol/Shape/Channel.rs";

const P264: &str =
	"Element/Rest/Configuration/Source/Schema/Protocol/Shape/Host_Method.rs";

const P265: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Shape/Param_Signature.rs";

const P266: &str =
	"Element/Rest/Configuration/Source/Schema/Protocol/Shape/Shape.rs";

const P267: &str = "Element/Rest/Configuration/Source/Schema/Protocol.rs";

const P268: &str =
	"Element/Rest/Configuration/Source/Schema/Shape/API_Param.rs";

const P269: &str = "Element/Rest/Configuration/Source/Schema/Shape/Field.rs";

const P270: &str =
	"Element/Rest/Configuration/Source/Schema/Shape/Interface.rs";

const P271: &str = "Element/Rest/Configuration/Source/Schema/Shape/Method.rs";

const P272: &str =
	"Element/Rest/Configuration/Source/Schema/Shape/Method_Param.rs";

const P273: &str = "Element/Rest/Configuration/Source/Schema/Shape/Model.rs";

const P274: &str = "Element/Rest/Configuration/Source/Schema/Types.rs";

const P275: &str = "Element/Rest/Configuration/Source/Schema/Unified.rs";

const P276: &str = "Element/Rest/Configuration/Source/Sequential/Outcome.rs";

const P277: &str = "Element/Rest/Configuration/Source/Sequential/Selection.rs";

const P278: &str =
	"Element/Rest/Configuration/Source/Server/Product/Resolved.rs";

const P279: &str = "Element/Rest/Configuration/Source/Server/Product.rs";

const P280: &str =
	"Element/Rest/Configuration/Source/Server/Stylesheet/Prefixer.rs";

const P281: &str = "Element/Rest/Configuration/Source/StaticBlock/Outcome.rs";

const P282: &str = "Element/Rest/Configuration/Source/StaticBlock/Refs.rs";

const P283: &str = "Element/Rest/Configuration/Source/Style/Compile/Struct.rs";

const P284: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Schema.rs";

const P285: &str = "Element/Rest/Configuration/Source/Substitute/Infer/Gap.rs";

const P286: &str =
	"Element/Rest/Configuration/Source/Substitute/Infer/Resolution.rs";

const P287: &str =
	"Element/Rest/Configuration/Source/Substitute/Infer/Surface.rs";

const P288: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Contract/Outcome.rs";

const P289: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Contract/Report.rs";

const P290: &str =
	"Element/Rest/Configuration/Source/Substitute/Select/Selection.rs";

const P291: &str =
	"Element/Rest/Configuration/Source/Substitute/Type/ExportBinding.rs";

const P292: &str =
	"Element/Rest/Configuration/Source/Substitute/Type/Materialization.rs";

const P293: &str =
	"Element/Rest/Configuration/Source/Substitute/Type/Substitution.rs";

const P294: &str =
	"Element/Rest/Configuration/Source/Substitute/Type/Surface.rs";

const P295: &str = "Element/Rest/Configuration/Source/Test/Build/Artifact.rs";

const P296: &str = "Element/Rest/Configuration/Source/Test/Build/Cache.rs";

const P297: &str = "Element/Rest/Configuration/Source/Test/Build/Check.rs";

const P298: &str = "Element/Rest/Configuration/Source/Test/Build/Compile.rs";

const P299: &str = "Element/Rest/Configuration/Source/Test/Build/Extension.rs";

const P300: &str = "Element/Rest/Configuration/Source/Test/Build/Plan.rs";

const P301: &str = "Element/Rest/Configuration/Source/Test/Build/Summary.rs";

const P302: &str = "Element/Rest/Configuration/Source/Test/Stage/Classify.rs";

const P303: &str = "Element/Rest/Configuration/Source/Test/Stage/Compile.rs";

const P304: &str = "Element/Rest/Configuration/Source/Test/Stage/Manifest.rs";

const P305: &str = "Element/Rest/Configuration/Source/Test/Stage/Runtime.rs";

const P306: &str = "Element/Rest/Configuration/Source/Worker/Info.rs";

const P307: &str = "Element/Rest/Configuration/Source/Worker/Kind.rs";

const P308: &str =
	"Element/Rest/Test/Accounts/github-auth-activation.selftest.mjs";

const P309: &str = "Element/Rest/Test/Boot/boot-rejection-sources.selftest.mjs";

const P310: &str = "Element/Rest/Test/FactScanCache/Precedence.rs";

const P311: &str = "Element/Rest/Test/FactScanCache/Support.rs";

const P312: &str = "Element/Rest/Test/Helper/Service.ts";

const P313: &str = "Element/Rest/Test/Modules.rs";

const P314: &str =
	"Element/Rest/Test/Rewrite/Pass/TelemetryAppender.selftest.mjs";

const P315: &str = "Element/Rest/Test/Server/Support/Fixture.rs";

const P316: &str = "Element/Rest/Test/Upstream/Automate.mjs";

const P317: &str = "Element/Rest/Test/Upstream/ElectronOracle.mjs";

const P318: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Target_Collector.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Context",

		CanonicalName: "Context",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Key",

		CanonicalName: "Key",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Payload",

		CanonicalName: "Payload",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Entry",

		CanonicalName: "Entry",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Decision",

		CanonicalName: "Decision",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Session",

		CanonicalName: "Session",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Tree_Session",

		CanonicalName: "Tree_Session",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Bundle_Load",

		CanonicalName: "Bundle_Load",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Apply::Configured::File_Result",

		CanonicalName: "File_Result",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Apply::Policy::Struct",

		CanonicalName: "ApplyPolicy",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Apply::Refusal::Struct",

		CanonicalName: "ApplyRefusal",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Apply::Report::Struct",

		CanonicalName: "ApplyReportRow",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Artifact::Copy::Step::Enum",

		CanonicalName: "CopyStepEnum",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Artifact::Model::Candidate::Struct",

		CanonicalName: "ModelCandidateRow",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Artifact::Model::Outcome::Enum",

		CanonicalName: "ModelOutcomeEnum",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Builder::Emit::Whole::Concatenate::Chunk",

		CanonicalName: "Chunk",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Builder::Struct",

		CanonicalName: "BundleBuilder",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Entry::Struct",

		CanonicalName: "BundleEntryRow",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Asset::Struct",

		CanonicalName: "ModelAsset",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Inputs::Struct",

		CanonicalName: "ModelInputs",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Manifest::Struct",

		CanonicalName: "ModelManifest",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Producer::Struct",

		CanonicalName: "ModelProducer",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Request::Struct",

		CanonicalName: "ModelRequestRow",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Runtime::Struct",

		CanonicalName: "ModelRuntime",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Mode::Enum",

		CanonicalName: "BundleModeEnum",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Outcome::Struct",

		CanonicalName: "BundleOutcomeRow",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Rolldown::Struct",

		CanonicalName: "BundleRolldown",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundle::Workbench::Variant::BundleVariantKind",

		CanonicalName: "BundleVariantKind",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Reason",

		CanonicalName: "Reason",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Decision",

		CanonicalName: "Decision",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Session",

		CanonicalName: "Session",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Counters",

		CanonicalName: "Counters",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Stats",

		CanonicalName: "Stats",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Cache::Archive",

		CanonicalName: "Archive",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Bundler::Options::Struct",

		CanonicalName: "BundlerOptionsRow",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Flag",

		CanonicalName: "Flag",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Verb_Flag",

		CanonicalName: "Verb_Flag",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Verb",

		CanonicalName: "Verb",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Parser::Root::Struct",

		CanonicalName: "ParserRootRow",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Parser::Verb::Enum",

		CanonicalName: "ParserVerbEnum",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Path::Entry::Struct",

		CanonicalName: "PathEntryRow",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Path::Options::Struct",

		CanonicalName: "PathOptionsRow",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Bundle::Struct",

		CanonicalName: "BuildBundle",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Compile::Struct",

		CanonicalName: "BuildCompileRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Live::Struct",

		CanonicalName: "WatchLive",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Mount::Struct",

		CanonicalName: "WatchMount",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Pipeline::Kind::Enum",

		CanonicalName: "PipelineKindEnum",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Pipeline::Runner",

		CanonicalName: "Runner",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Reload::Session::Server::Struct",

		CanonicalName: "SessionServer",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Reload::Session::State::Struct",

		CanonicalName: "SessionStateRow",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Root::Package::Struct",

		CanonicalName: "RootPackageRow",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Struct",

		CanonicalName: "BuildWatch",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Build::WorkbenchBundle::Struct",

		CanonicalName: "BuildWorkbenchBundle",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePass::Pass",

		CanonicalName: "Pass",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePass::Outcome",

		CanonicalName: "Outcome",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Kind",

		CanonicalName: "Kind",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Decision",

		CanonicalName: "Decision",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary",

		CanonicalName: "Summary",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Counters",

		CanonicalName: "Counters",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::Stage::Decision",

		CanonicalName: "Decision",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Diagnostic::Struct",

		CanonicalName: "RunDiagnostic",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Failure::Enum",

		CanonicalName: "RunFailure",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Rebase::Context::Struct",

		CanonicalName: "RebaseContextRow",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Summary::Struct",

		CanonicalName: "RunSummaryRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Actual::Struct",

		CanonicalName: "WatchActual",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Poll::Stamp",

		CanonicalName: "Stamp",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Rebuild::Trait",

		CanonicalName: "WatchRebuild",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Scope::Struct",

		CanonicalName: "WatchScopeRow",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Capture",

		CanonicalName: "Capture",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Broken",

		CanonicalName: "Broken",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Recorded",

		CanonicalName: "Recorded",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Unrunnable",

		CanonicalName: "Unrunnable",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Metric::Struct",

		CanonicalName: "CompilerMetric",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Output::Emit::Struct",

		CanonicalName: "OutputEmit",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Stage::Generate::Struct",

		CanonicalName: "StageGenerateRow",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Compiler::Struct",

		CanonicalName: "RestCompiler",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::ModuleFormat::Enum",

		CanonicalName: "ConfigurationModuleFormat",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Compile::Struct",

		CanonicalName: "RequestCompileRow",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Compiler::Struct",

		CanonicalName: "RequestCompilerRow",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Declared::Struct",

		CanonicalName: "ModelDeclaredRow",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Effective::Struct",

		CanonicalName: "ModelEffective",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Origin::Enum",

		CanonicalName: "ModelOriginEnum",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Request::Profile::Struct",

		CanonicalName: "RequestProfile",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::Bundle::Struct",

		CanonicalName: "StageBundleRow",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::Generate::Struct",

		CanonicalName: "StageGenerateRowType",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::NLS::Struct",

		CanonicalName: "StageNLS",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::Parse::Struct",

		CanonicalName: "StageParse",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::Transform::Struct",

		CanonicalName: "StageTransform",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Transformation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Stage::Worker::Struct",

		CanonicalName: "StageWorker",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configure::EditContext::Collector::Struct",

		CanonicalName: "EditContextCollectorRow",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configure::EditContext::Edit::Struct",

		CanonicalName: "EditContextEdit",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configure::Selection::Struct",

		CanonicalName: "ConfigureSelection",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configure::Subject::Enum",

		CanonicalName: "ConfigureSubject",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configure::Terminal::Finder::Struct",

		CanonicalName: "TerminalFinderRow",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Coordinate::SourceByteOffset::Struct",

		CanonicalName: "CoordinateSourceByteOffset",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Coordinate::UTF16Offset::Struct",

		CanonicalName: "CoordinateUTF16Offset",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Define::Folding::Const::Enum",

		CanonicalName: "FoldingConst",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Define::Folding::Folder::Struct",

		CanonicalName: "FoldingFolder",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Define::Rewriting::Replacer::Struct",

		CanonicalName: "RewritingReplacer",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Define::Rule::Struct",

		CanonicalName: "DefineRuleRow",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Disable::Liveness::Candidate",

		CanonicalName: "Candidate",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Disable::Liveness::Verdict",

		CanonicalName: "Verdict",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Disable::Outcome::Enum",

		CanonicalName: "DisableOutcomeEnum",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Disable::Selection::Struct",

		CanonicalName: "DisableSelectionRow",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Disable::Subject::Enum",

		CanonicalName: "DisableSubjectEnum",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Exclude::BuiltIn::Decision",

		CanonicalName: "Decision",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Exclude::BuiltIn::Entry",

		CanonicalName: "Entry",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Exclude::Exclusion::Struct",

		CanonicalName: "ExcludeExclusion",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Exclude::Kind::Enum",

		CanonicalName: "ExcludeKindEnum",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Expose::Accessor::Report::Struct",

		CanonicalName: "AccessorReportRow",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Expose::Patch::Anchors::Struct",

		CanonicalName: "PatchAnchors",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Expose::Patch::Outcome::Enum",

		CanonicalName: "PatchOutcomeEnum",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Builtin::Fn::Request",

		CanonicalName: "Request",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Builtin::Fn::Outcome",

		CanonicalName: "Outcome",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Builtin::Mode::Enum::Enum",

		CanonicalName: "BuiltinModeEnum",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Builtin::Pin::Struct",

		CanonicalName: "BuiltinPin",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Catalog::Outcome::Struct",

		CanonicalName: "CatalogOutcomeRow",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Compile::Esm_Syntax::Detector",

		CanonicalName: "Detector",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Compile::Incremental::Plan",

		CanonicalName: "Plan",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Compile::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Compile::Pending_Tree",

		CanonicalName: "Pending_Tree",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Compile::Server_Tree",

		CanonicalName: "Server_Tree",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Manifest::Found::Struct",

		CanonicalName: "ManifestFound",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Packages::Incremental::Plan",

		CanonicalName: "Plan",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Packages::Tests::WorkingDirectory",

		CanonicalName: "WorkingDirectory",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Packages::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewBundleKind",

		CanonicalName: "WebviewBundleKind",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewGroupedBundleKind",

		CanonicalName: "WebviewGroupedBundleKind",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewPdfCmapKind",

		CanonicalName: "WebviewPDFCmapKind",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewPdfFontKind",

		CanonicalName: "WebviewPDFFontKind",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Entry",

		CanonicalName: "Entry",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Extension::Webview::Grouped_Entry",

		CanonicalName: "Grouped_Entry",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Collector::Struct",

		CanonicalName: "MatchCollectorRow",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Extract::Index::Struct",

		CanonicalName: "ExtractIndexRow",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Helpers::Struct",

		CanonicalName: "HelperHelpers",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Site::Struct",

		CanonicalName: "HelperSite",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Site_Collector::Struct",

		CanonicalName: "HelperSite_Collector",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Hit::Struct",

		CanonicalName: "MatchHit",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Mine::Collector::Struct",

		CanonicalName: "MineCollectorRow",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Analysis::Mine::Hit::Struct",

		CanonicalName: "MineHitRow",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Declaration::Commands::Collector::Struct",

		CanonicalName: "CommandsCollectorRow",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Declaration::Conditions::Collector::Struct",

		CanonicalName: "ConditionsCollectorRow",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Declaration::Schemas::Collector::Struct",

		CanonicalName: "SchemasCollectorRow",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Declaration::Services::Names_Collector::Struct",

		CanonicalName: "ServicesNames_Collector",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Family::Source_Kind",

		CanonicalName: "Source_Kind",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Family::Source",

		CanonicalName: "Source",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Family::Family",

		CanonicalName: "Family",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Manifest::Count",

		CanonicalName: "Count",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::Consts::Collector::Struct",

		CanonicalName: "ConstsCollectorRow",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::Enums::Collector::Struct",

		CanonicalName: "EnumsCollectorRow",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::Events::Collector::Struct",

		CanonicalName: "EventsCollectorRow",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::Menus::Collector::Struct",

		CanonicalName: "MenusCollectorRow",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::Menus::Fields::Struct",

		CanonicalName: "MenusFieldsRow",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Member::StateFamilies::Collector::Struct",

		CanonicalName: "StateFamiliesCollectorRow",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Garbage_Collect::Reference",

		CanonicalName: "Reference",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Index::Entry",

		CanonicalName: "Entry",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Migration::Report",

		CanonicalName: "Report",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Migration::Expected",

		CanonicalName: "Expected",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Record::Data",

		CanonicalName: "Data",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Record::Struct",

		CanonicalName: "CacheRecordRow",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Store::Session",

		CanonicalName: "Session",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Change::Struct",

		CanonicalName: "ContractChangeRow",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Cursor::Struct",

		CanonicalName: "ContractCursor",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Receipt::Struct",

		CanonicalName: "ContractReceipt",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Revision::Struct",

		CanonicalName: "ContractRevision",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::TimelineRow::Struct",

		CanonicalName: "ContractTimelineRow",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::SumCount",

		CanonicalName: "SumCount",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::UnionSet",

		CanonicalName: "UnionSet",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::AccumulateMined",

		CanonicalName: "AccumulateMined",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Outcome::Struct",

		CanonicalName: "ScanOutcomeRow",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Partial::Struct",

		CanonicalName: "ScanPartial",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Run::Source::Struct",

		CanonicalName: "RunSourceRow",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Run::With::NeverCombine",

		CanonicalName: "NeverCombine",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Scan::Symbols::Struct",

		CanonicalName: "ScanSymbols",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Stage::Stage",

		CanonicalName: "Stage",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Surface::ChannelCall::Collector::Struct",

		CanonicalName: "ChannelCallCollectorRow",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Surface::IPCRendererUse::Collector::Struct",

		CanonicalName: "IPCRendererUseCollectorRow",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Surface::VSCodeAPI::Collector::Struct",

		CanonicalName: "VSCodeAPICollectorRow",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Category",

		CanonicalName: "Category",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Change",

		CanonicalName: "Change",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Member",

		CanonicalName: "Member",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::ChangeRow",

		CanonicalName: "ChangeRow",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Decision",

		CanonicalName: "Decision",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::OverlayRow",

		CanonicalName: "OverlayRow",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Overlay",

		CanonicalName: "Overlay",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamFact",

		CanonicalName: "UpstreamFact",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamFactKind",

		CanonicalName: "UpstreamFactKind",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamRow",

		CanonicalName: "UpstreamRow",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Constants::Row::Struct",

		CanonicalName: "ConstantsRowRow",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Property",

		CanonicalName: "Property",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::DefaultRow",

		CanonicalName: "DefaultRow",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Finding",

		CanonicalName: "Finding",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Model",

		CanonicalName: "Model",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Command",

		CanonicalName: "Command",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Menu",

		CanonicalName: "Menu",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Keybinding",

		CanonicalName: "Keybinding",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::When_Clause",

		CanonicalName: "When_Clause",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Configuration",

		CanonicalName: "Configuration",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::View",

		CanonicalName: "View",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Activation",

		CanonicalName: "Activation",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Route_Row",

		CanonicalName: "Route_Row",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Model",

		CanonicalName: "Model",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Source::Extracted",

		CanonicalName: "Extracted",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Resolved_Entry",

		CanonicalName: "Resolved_Entry",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Module",

		CanonicalName: "Module",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Import_Binding",

		CanonicalName: "Import_Binding",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Object_Key",

		CanonicalName: "Object_Key",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Object_Entry",

		CanonicalName: "Object_Entry",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Index",

		CanonicalName: "Index",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Origin",

		CanonicalName: "Origin",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Classified",

		CanonicalName: "Classified",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Summary",

		CanonicalName: "Summary",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Finding",

		CanonicalName: "Finding",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Report",

		CanonicalName: "Report",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Expected",

		CanonicalName: "Expected",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct",

		CanonicalName: "ContractRowRow",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Contract::WireRow::Struct",

		CanonicalName: "ContractWireRow",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Fn::Domain_Outcome",

		CanonicalName: "Domain_Outcome",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Parity::PolicyRow",

		CanonicalName: "PolicyRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Parity::ParitySnapshot",

		CanonicalName: "ParitySnapshot",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Syntax::Delegates::Seek",

		CanonicalName: "Seek",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Identity::Upstream",

		CanonicalName: "Upstream",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::UpstreamIdentityKind",

		CanonicalName: "UpstreamIdentityKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::CompatibilityKind",

		CanonicalName: "CompatibilityKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::EffectClaimKind",

		CanonicalName: "EffectClaimKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeProtocolKind",

		CanonicalName: "VSCodeProtocolKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeSchemaKind",

		CanonicalName: "VSCodeSchemaKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeAPIKind",

		CanonicalName: "VSCodeAPIKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeDTSKind",

		CanonicalName: "VSCodeDTSKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::ConstantKind",

		CanonicalName: "ConstantKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::LifecyclePhaseKind",

		CanonicalName: "LifecyclePhaseKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::FactSnapshotKind",

		CanonicalName: "FactSnapshotKind",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Fn::Prepared",

		CanonicalName: "Prepared",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Write::Row",

		CanonicalName: "Row",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Write::Entry",

		CanonicalName: "Entry",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Flavor::Enum",

		CanonicalName: "RestFlavor",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Hoist::Outcome::Enum",

		CanonicalName: "HoistOutcomeEnum",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::ModuleID::Struct",

		CanonicalName: "IdentityModuleID",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::OperationID::Struct",

		CanonicalName: "IdentityOperationID",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::ResourceID::Struct",

		CanonicalName: "IdentityResourceID",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::Snapshot::Struct",

		CanonicalName: "IdentitySnapshotRow",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::Space::Struct",

		CanonicalName: "IdentitySpace",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Identity::SymbolID::Struct",

		CanonicalName: "IdentitySymbolID",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::decorate::Decorator",

		CanonicalName: "Decorator",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateMetadata::MetadataDecorator",

		CanonicalName: "MetadataDecorator",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateMetadata::MetadataReflect",

		CanonicalName: "MetadataReflect",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateParam::ParameterDecorator",

		CanonicalName: "ParameterDecorator",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::usingCtx::Disposable",

		CanonicalName: "Disposable",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Inline::Runtime::usingCtx::UsingScope",

		CanonicalName: "UsingScope",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Insert::Outcome::Enum",

		CanonicalName: "InsertOutcomeEnum",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Layout::Struct",

		CanonicalName: "RestLayoutRow",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Mangle::Collector::Struct",

		CanonicalName: "MangleCollectorRow",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Mangle::Fn::Renamer",

		CanonicalName: "Renamer",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Installed::Candidate",

		CanonicalName: "Candidate",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Installed::Catalog",

		CanonicalName: "Catalog",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Manifest::Declared",

		CanonicalName: "Declared",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Package::Struct",

		CanonicalName: "ModulesPackageRow",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Requirement",

		CanonicalName: "Requirement",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Placement",

		CanonicalName: "Placement",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Resolved",

		CanonicalName: "Resolved",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Node",

		CanonicalName: "Node",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Edge",

		CanonicalName: "Edge",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Modules::Place::Demand",

		CanonicalName: "Demand",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Bundle::Struct",

		CanonicalName: "NLSBundleRow",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Entry::Struct",

		CanonicalName: "NLSEntryRow",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Extract::Contract::Key::Enum",

		CanonicalName: "ContractKeyEnum",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Extract::Contract::Module::Struct",

		CanonicalName: "ContractModuleRow",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Keys::Struct",

		CanonicalName: "VisitKeys",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Messages_Keys::Struct",

		CanonicalName: "VisitMessages_Keys",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Module_Keys::Struct",

		CanonicalName: "VisitModule_Keys",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Replace::Contract::Hit::Struct",

		CanonicalName: "ContractHitRow",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::NLS::Replace::Rewrite::Collector::Struct",

		CanonicalName: "RewriteCollectorRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Plan::ID::Type",

		CanonicalName: "PlanIDType",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Plan::Pass::Struct",

		CanonicalName: "PlanPassRow",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Plan::Refusal::Enum",

		CanonicalName: "PlanRefusalEnum",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Plan::Set::Type",

		CanonicalName: "PlanSet",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Decision::Enum",

		CanonicalName: "PolicyDecisionEnum",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Grant::Struct",

		CanonicalName: "PolicyGrant",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::BuiltInOmissionKind",

		CanonicalName: "BuiltInOmissionKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ModulePruneKind",

		CanonicalName: "ModulePruneKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ModulePlatformKind",

		CanonicalName: "ModulePlatformKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ReachTopicKind",

		CanonicalName: "ReachTopicKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::LeanDeltaKind",

		CanonicalName: "LeanDeltaKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TelemetryHostKind",

		CanonicalName: "TelemetryHostKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TelemetrySubpathKind",

		CanonicalName: "TelemetrySubpathKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ServiceWorkerEditKind",

		CanonicalName: "ServiceWorkerEditKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ExtensionEntrySourceKind",

		CanonicalName: "ExtensionEntrySourceKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ProductReplacementKind",

		CanonicalName: "ProductReplacementKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ServerServiceKind",

		CanonicalName: "ServerServiceKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ServerExcludeKind",

		CanonicalName: "ServerExcludeKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::PayloadDisabledKind",

		CanonicalName: "PayloadDisabledKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::RewriteOwnedModuleKind",

		CanonicalName: "RewriteOwnedModuleKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestHarnessFileKind",

		CanonicalName: "TestHarnessFileKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestFixtureKind",

		CanonicalName: "TestFixtureKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestPackageKind",

		CanonicalName: "TestPackageKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestCompileKind",

		CanonicalName: "TestCompileKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestSuiteKind",

		CanonicalName: "TestSuiteKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestCarryKind",

		CanonicalName: "TestCarryKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::TestRunnerKind",

		CanonicalName: "TestRunnerKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Policy::Schema::ExcludeFamilyKind",

		CanonicalName: "ExcludeFamilyKind",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Prerequisite::ExtensionPoint::Contract::Found::Struct",

		CanonicalName: "ContractFoundRow",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Prerequisite::ExtensionPoint::Visit::Collector::Struct",

		CanonicalName: "VisitCollectorRow",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Reach::Explore::Topology::Graph::Struct",

		CanonicalName: "TopologyGraphRow",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Reach::Support::Collector::Struct",

		CanonicalName: "SupportCollectorRow",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Realize::Context::Struct",

		CanonicalName: "RealizeContextRow",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Realize::Outcome::Enum",

		CanonicalName: "RealizeOutcomeEnum",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Receipt::Receipt::Struct",

		CanonicalName: "ReceiptReceiptRow",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Replace::Literal::Outcome::Enum",

		CanonicalName: "LiteralOutcomeEnum",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Replace::Literal::Rule::Struct",

		CanonicalName: "LiteralRuleRow",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Replace::Package::PackageRoot::Struct",

		CanonicalName: "PackagePackageRoot",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Ast::Method_Span::Finder",

		CanonicalName: "Finder",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Ast::Placeholder::Collector",

		CanonicalName: "Collector",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Ast::Placeholder::Literal",

		CanonicalName: "Literal",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Builtin::Scanner::BuiltinScanner",

		CanonicalName: "BuiltinScanner",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Contract::Placement::Struct",

		CanonicalName: "ContractPlacementRow",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Asset::Files::Finder",

		CanonicalName: "Finder",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Asset::Report::Struct",

		CanonicalName: "AssetReportRow",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Builtin::Result::Report::Struct",

		CanonicalName: "ResultReportRow",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::ExtHostAPIBinding::Report::Struct",

		CanonicalName: "ExtHostAPIBindingReportRow",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Filesystem::Report",

		CanonicalName: "Report",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Filesystem::Finder",

		CanonicalName: "Finder",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Icon::Report::Struct",

		CanonicalName: "IconReportRow",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Search::Files::Finder",

		CanonicalName: "Finder",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Search::Report::Struct",

		CanonicalName: "SearchReportRow",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Static::Report::Struct",

		CanonicalName: "StaticReportRow",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Telemetry::Files::Collector",

		CanonicalName: "Collector",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Pass::Telemetry::Report::Struct",

		CanonicalName: "TelemetryReportRow",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::FileSystemRequest",

		CanonicalName: "FileSystemRequest",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::FileSystemResponse",

		CanonicalName: "FileSystemResponse",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::ProtocolHandler",

		CanonicalName: "ProtocolHandler",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRendererEvent",

		CanonicalName: "IPCRendererEvent",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRenderer",

		CanonicalName: "IPCRenderer",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::ReplyHandler",

		CanonicalName: "ReplyHandler",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::SendToRequest",

		CanonicalName: "SendToRequest",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::ChannelEventWire",

		CanonicalName: "ChannelEventWire",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRendererImpl",

		CanonicalName: "IPCRendererImpl",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::Window",

		CanonicalName: "Window",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessVersions",

		CanonicalName: "ProcessVersions",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessCPUUsage",

		CanonicalName: "ProcessCPUUsage",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessMemoryInfo",

		CanonicalName: "ProcessMemoryInfo",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessEventType",

		CanonicalName: "ProcessEventType",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessEventListener",

		CanonicalName: "ProcessEventListener",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessConfig",

		CanonicalName: "ProcessConfiguration",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessPolyfill",

		CanonicalName: "ProcessPolyfill",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::InvokeFn",

		CanonicalName: "InvokeFunction",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriEvent",

		CanonicalName: "TauriEvent",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriInternals",

		CanonicalName: "TauriInternals",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriGlobal",

		CanonicalName: "TauriGlobal",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Telemetry::PolyfillTelemetry",

		CanonicalName: "PolyfillTelemetry",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::RAFEntry",

		CanonicalName: "RAFEntry",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionObserverInit",

		CanonicalName: "FastIntersectionObserverInit",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionEntry",

		CanonicalName: "FastIntersectionEntry",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionObserver",

		CanonicalName: "FastIntersectionObserver",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerIdleValue::SyntheticIdleDeadline",

		CanonicalName: "SyntheticIdleDeadline",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::ServicesAccessor",

		CanonicalName: "ServicesAccessor",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::LifecycleService",

		CanonicalName: "LifecycleService",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::CelServices",

		CanonicalName: "CelServices",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::TelemetryConsentOff::PrebakeKey",

		CanonicalName: "PrebakeKey",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Program::Terminal::Body::TerminalBody",

		CanonicalName: "TerminalBody",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Resource::Loader::Collector::Struct",

		CanonicalName: "LoaderCollectorRow",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Resource::SecretStorage::Collector",

		CanonicalName: "Collector",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Resource::Worker::Workers::Struct",

		CanonicalName: "WorkerWorkers",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Drag::Selectors::Struct",

		CanonicalName: "DragSelectors",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Asset::Struct",

		CanonicalName: "ContractAssetRow",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Entry::Struct",

		CanonicalName: "ContractEntryRow",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Refusal::Struct",

		CanonicalName: "ContractRefusalRow",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Report::Struct",

		CanonicalName: "ContractReportRowType",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Sheet::Struct",

		CanonicalName: "ContractSheet",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Table::Payload_Table::Schema::PayloadTableKind",

		CanonicalName: "PayloadTableKind",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Effect::Enum",

		CanonicalName: "ContractEffectEnum",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Find::Enum",

		CanonicalName: "ContractFind",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Place::Enum",

		CanonicalName: "ContractPlace",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Step::Struct",

		CanonicalName: "ContractStepRow",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Match::Matcher::Struct",

		CanonicalName: "MatchMatcher",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Render::Fill_Scripts::Finder",

		CanonicalName: "Finder",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Terminal::Effect::Enum",

		CanonicalName: "TerminalEffectEnum",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::Apply::Patch_Sandbox_Element::Finder",

		CanonicalName: "Finder",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::Contract::Effect::Enum",

		CanonicalName: "ContractEffectEnumType",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker::Edit_Text",

		CanonicalName: "Edit_Text",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum",

		CanonicalName: "ServiceWorkerStepEnum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::API::Struct",

		CanonicalName: "SchemaAPI",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Collect::Interface_Collector::Struct",

		CanonicalName: "CollectInterface_Collector",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Collect::Languages_Collector::Struct",

		CanonicalName: "CollectLanguages_Collector",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Fixture::Build::Type_References::Struct",

		CanonicalName: "BuildType_References",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Inventory::Dts::Struct",

		CanonicalName: "InventoryDts",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Inventory::Parse::Proxy_Collector::Struct",

		CanonicalName: "ParseProxy_Collector",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Inventory::Protocol::Struct",

		CanonicalName: "InventoryProtocol",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Parse::Protocol_Collector::Struct",

		CanonicalName: "ParseProtocol_Collector",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Channel::Struct",

		CanonicalName: "ShapeChannelRow",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Host_Method::Struct",

		CanonicalName: "ShapeHost_Method",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Param_Signature::Struct",

		CanonicalName: "ShapeParam_Signature",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Shape::Struct",

		CanonicalName: "ShapeShapeRow",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Protocol::Struct",

		CanonicalName: "SchemaProtocolRow",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::API_Param::Struct",

		CanonicalName: "ShapeAPI_Param",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::Field::Struct",

		CanonicalName: "ShapeField",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::Interface::Struct",

		CanonicalName: "ShapeInterface",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::Method::Struct",

		CanonicalName: "ShapeMethod",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::Method_Param::Struct",

		CanonicalName: "ShapeMethod_Param",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Shape::Model::Struct",

		CanonicalName: "ShapeModelRow",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Types::Struct",

		CanonicalName: "SchemaTypes",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Unified::Struct",

		CanonicalName: "SchemaUnified",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Sequential::Outcome::Enum",

		CanonicalName: "SequentialOutcomeEnum",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Sequential::Selection::Struct",

		CanonicalName: "SequentialSelectionRow",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Server::Product::Resolved::Struct",

		CanonicalName: "ProductResolvedRow",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Server::Product::Struct",

		CanonicalName: "ServerProduct",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Server::Stylesheet::Prefixer::Struct",

		CanonicalName: "StylesheetPrefixer",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::StaticBlock::Outcome::Enum",

		CanonicalName: "StaticBlockOutcomeEnum",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::StaticBlock::Refs::Struct",

		CanonicalName: "StaticBlockRefs",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Style::Compile::Struct::Struct",

		CanonicalName: "StyleCompileRow",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Contract::Schema::SubstitutionKind",

		CanonicalName: "SubstitutionKind",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Infer::Gap::Struct",

		CanonicalName: "InferGap",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Infer::Resolution::Enum",

		CanonicalName: "InferResolution",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Infer::Surface::Struct",

		CanonicalName: "InferSurface",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Install::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Install::Contract::Report::Struct",

		CanonicalName: "ContractReportRowType",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Select::Selection::Enum",

		CanonicalName: "SelectSelectionEnum",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Type::ExportBinding::Struct",

		CanonicalName: "TypeExportBinding",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Type::Materialization::Enum",

		CanonicalName: "TypeMaterialization",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Type::Substitution::Struct",

		CanonicalName: "TypeSubstitution",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Substitute::Type::Surface::Enum",

		CanonicalName: "TypeSurfaceEnum",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Module_Row",

		CanonicalName: "Module_Row",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Fixture_Row",

		CanonicalName: "Fixture_Row",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Harness_Row",

		CanonicalName: "Harness_Row",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Assembled",

		CanonicalName: "Assembled",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Written",

		CanonicalName: "Written",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Artifact::stripping",

		CanonicalName: "stripping",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Cache::Compiled",

		CanonicalName: "Compiled",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Check::Report",

		CanonicalName: "Report",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Compile::Compiled",

		CanonicalName: "Compiled",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Compile::Report",

		CanonicalName: "Report",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Compile",

		CanonicalName: "Compile",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Suite",

		CanonicalName: "Suite",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Carry",

		CanonicalName: "Carry",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Plan_Entry",

		CanonicalName: "Plan_Entry",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Module_Row",

		CanonicalName: "Module_Row",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::File_Row",

		CanonicalName: "File_Row",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Report",

		CanonicalName: "Report",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Extension::Esm_Detector",

		CanonicalName: "Esm_Detector",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Plan::Entry",

		CanonicalName: "Entry",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Build::Summary::Summary",

		CanonicalName: "Summary",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Host",

		CanonicalName: "Host",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Requirements",

		CanonicalName: "Requirements",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Struct",

		CanonicalName: "StageClassify",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Specifier_Collector",

		CanonicalName: "Specifier_Collector",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Compile::Compiled",

		CanonicalName: "Compiled",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Compile::Report",

		CanonicalName: "Report",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Manifest::Build_Info",

		CanonicalName: "Build_Info",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Fixture",

		CanonicalName: "Fixture",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Package",

		CanonicalName: "Package",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Package_Status",

		CanonicalName: "Package_Status",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Report",

		CanonicalName: "Report",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Planned_Package",

		CanonicalName: "Planned_Package",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Worker::Info::Struct",

		CanonicalName: "WorkerInfo",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Worker::Kind::Enum",

		CanonicalName: "WorkerKindEnum",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeURIEventHandler",

		CanonicalName: "FakeURIEventHandler",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeGitHubSessionEngine",

		CanonicalName: "FakeGitHubSessionEngine",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeGitHubEnterpriseAuthenticationProvider",

		CanonicalName: "FakeGitHubEnterpriseAuthenticationProvider",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Boot::boot-rejection-sources.selftest::Service",

		CanonicalName: "Service",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::FactScanCache::Precedence::NeverCombine",

		CanonicalName: "NeverCombine",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::FactScanCache::Support::Scratch",

		CanonicalName: "Scratch",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Helper::Service::Service",

		CanonicalName: "Service",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Modules::WorkingDirectory",

		CanonicalName: "WorkingDirectory",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::GetterOnlyClient",

		CanonicalName: "GetterOnlyClient",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::SetterClient",

		CanonicalName: "SetterClient",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::ThrowingSetterClient",

		CanonicalName: "ThrowingSetterClient",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::ThrowingTrackClient",

		CanonicalName: "ThrowingTrackClient",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Server::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Upstream::Automate::UsageError",

		CanonicalName: "UsageError",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Test::Upstream::ElectronOracle::OracleError",

		CanonicalName: "OracleError",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Schema::Collect::Target_Collector::Struct",

		CanonicalName: "Struct",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
