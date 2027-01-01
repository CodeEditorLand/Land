//! # Carrier::Ontology::Migration::Modules::Rest: Element/Rest module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by
//!   Element/Rest; each row records the file path, its inline module names and
//!   the shared namespace classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Element/Rest/Configuration/Build/Cache/Hash.rs";

const P1: &str = "Element/Rest/Configuration/Build/Cache.rs";

const P2: &str = "Element/Rest/Configuration/Build/Compile.rs";

const P3: &str = "Element/Rest/Configuration/Build.rs";

const P4: &str = "Element/Rest/Configuration/Source/Apply/Policy.rs";

const P5: &str = "Element/Rest/Configuration/Source/Apply.rs";

const P6: &str = "Element/Rest/Configuration/Source/Artifact/Copy/One.rs";

const P7: &str = "Element/Rest/Configuration/Source/Artifact/Copy.rs";

const P8: &str = "Element/Rest/Configuration/Source/Artifact/Model.rs";

const P9: &str = "Element/Rest/Configuration/Source/Artifact/Operation.rs";

const P10: &str = "Element/Rest/Configuration/Source/Artifact/Place.rs";

const P11: &str =
	"Element/Rest/Configuration/Source/Artifact/Server/Candidate.rs";

const P12: &str = "Element/Rest/Configuration/Source/Artifact/Server.rs";

const P13: &str = "Element/Rest/Configuration/Source/Artifact.rs";

const P14: &str = "Element/Rest/Configuration/Source/Boundary/Scan.rs";

const P15: &str = "Element/Rest/Configuration/Source/Boundary.rs";

const P16: &str =
	"Element/Rest/Configuration/Source/Bundle/Builder/Construct.rs";

const P17: &str = "Element/Rest/Configuration/Source/Bundle/Builder/Emit/Whole/Concatenate.rs";

const P18: &str =
	"Element/Rest/Configuration/Source/Bundle/Builder/Emit/Whole.rs";

const P19: &str = "Element/Rest/Configuration/Source/Bundle/Builder/Emit.rs";

const P20: &str = "Element/Rest/Configuration/Source/Bundle/Builder/Entry.rs";

const P21: &str = "Element/Rest/Configuration/Source/Bundle/Builder/Query.rs";

const P22: &str = "Element/Rest/Configuration/Source/Bundle/Builder.rs";

const P23: &str = "Element/Rest/Configuration/Source/Bundle/Entry.rs";

const P24: &str =
	"Element/Rest/Configuration/Source/Bundle/Manifest/Constants.rs";

const P25: &str = "Element/Rest/Configuration/Source/Bundle/Manifest/Hash.rs";

const P26: &str = "Element/Rest/Configuration/Source/Bundle/Manifest/Model.rs";

const P27: &str = "Element/Rest/Configuration/Source/Bundle/Manifest.rs";

const P28: &str = "Element/Rest/Configuration/Source/Bundle/Mode.rs";

const P29: &str = "Element/Rest/Configuration/Source/Bundle/Rolldown.rs";

const P30: &str =
	"Element/Rest/Configuration/Source/Bundle/Workbench/Assets.rs";

const P31: &str =
	"Element/Rest/Configuration/Source/Bundle/Workbench/Entry/Collect_Files.rs";

const P32: &str = "Element/Rest/Configuration/Source/Bundle/Workbench/Entry/Rewrite_Import.rs";

const P33: &str = "Element/Rest/Configuration/Source/Bundle/Workbench/Entry.rs";

const P34: &str = "Element/Rest/Configuration/Source/Bundle/Workbench/Fn.rs";

const P35: &str = "Element/Rest/Configuration/Source/Bundle/Workbench/Input.rs";

const P36: &str =
	"Element/Rest/Configuration/Source/Bundle/Workbench/Publish.rs";

const P37: &str =
	"Element/Rest/Configuration/Source/Bundle/Workbench/Variant.rs";

const P38: &str = "Element/Rest/Configuration/Source/Bundle/Workbench.rs";

const P39: &str = "Element/Rest/Configuration/Source/Bundle.rs";

const P40: &str = "Element/Rest/Configuration/Source/Bundler/Cache.rs";

const P41: &str = "Element/Rest/Configuration/Source/Bundler/Options.rs";

const P42: &str = "Element/Rest/Configuration/Source/Bundler.rs";

const P43: &str = "Element/Rest/Configuration/Source/CLI/Parser/Registry.rs";

const P44: &str = "Element/Rest/Configuration/Source/CLI/Parser/Verb.rs";

const P45: &str = "Element/Rest/Configuration/Source/CLI/Parser.rs";

const P46: &str = "Element/Rest/Configuration/Source/CLI/Path/Entry.rs";

const P47: &str = "Element/Rest/Configuration/Source/CLI/Path/Options.rs";

const P48: &str = "Element/Rest/Configuration/Source/CLI/Path/Parallel.rs";

const P49: &str = "Element/Rest/Configuration/Source/CLI/Path.rs";

const P50: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Bundle.rs";

const P51: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Compile.rs";

const P52: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Inject/Contract.rs";

const P53: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Inject.rs";

const P54: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Live/Fn.rs";

const P55: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Live.rs";

const P56: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/Machine.rs";

const P57: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model.rs";

const P58: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Mount.rs";

const P59: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Owner.rs";

const P60: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Prepare.rs";

const P61: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Query.rs";

const P62: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run.rs";

const P63: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline.rs";

const P64: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/HTTP.rs";

const P65: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Listen.rs";

const P66: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Session/Server.rs";

const P67: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Session/State.rs";

const P68: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/Session.rs";

const P69: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/TLS.rs";

const P70: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload.rs";

const P71: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Root/Packages.rs";

const P72: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Root.rs";

const P73: &str = "Element/Rest/Configuration/Source/CLI/Run/Build/Watch.rs";

const P74: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Build/WorkbenchBundle.rs";

const P75: &str = "Element/Rest/Configuration/Source/CLI/Run/Build.rs";

const P76: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable.rs";

const P77: &str = "Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs";

const P78: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/History.rs";

const P79: &str = "Element/Rest/Configuration/Source/CLI/Run/Inspect.rs";

const P80: &str =
	"Element/Rest/Configuration/Source/CLI/Run/Service/Provider.rs";

const P81: &str = "Element/Rest/Configuration/Source/CLI/Run/Service/Record.rs";

const P82: &str = "Element/Rest/Configuration/Source/CLI/Run/Service/Server.rs";

const P83: &str = "Element/Rest/Configuration/Source/CLI/Run/Service.rs";

const P84: &str = "Element/Rest/Configuration/Source/CLI/Run.rs";

const P85: &str = "Element/Rest/Configuration/Source/CLI.rs";

const P86: &str = "Element/Rest/Configuration/Source/Compiler/BuildCache.rs";

const P87: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Build.rs";

const P88: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Diagnostic.rs";

const P89: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Failure.rs";

const P90: &str = "Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Rebase/Program.rs";

const P91: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Rebase.rs";

const P92: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Source.rs";

const P93: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Summary.rs";

const P94: &str = "Element/Rest/Configuration/Source/Compiler/Lifecycle/Run.rs";

const P95: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Actual.rs";

const P96: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Adapter.rs";

const P97: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Poll.rs";

const P98: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Scope.rs";

const P99: &str =
	"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch.rs";

const P100: &str = "Element/Rest/Configuration/Source/Compiler/Lifecycle.rs";

const P101: &str = "Element/Rest/Configuration/Source/Compiler/Output/Emit.rs";

const P102: &str = "Element/Rest/Configuration/Source/Compiler/Output.rs";

const P103: &str =
	"Element/Rest/Configuration/Source/Compiler/Stage/Compile.rs";

const P104: &str = "Element/Rest/Configuration/Source/Compiler/Stage/Format.rs";

const P105: &str =
	"Element/Rest/Configuration/Source/Compiler/Stage/Generate.rs";

const P106: &str = "Element/Rest/Configuration/Source/Compiler/Stage.rs";

const P107: &str = "Element/Rest/Configuration/Source/Compiler.rs";

const P108: &str =
	"Element/Rest/Configuration/Source/Configuration/ModuleFormat.rs";

const P109: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Compile.rs";

const P110: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Compiler/JSX.rs";

const P111: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Compiler.rs";

const P112: &str = "Element/Rest/Configuration/Source/Configuration/Request/Effective/Model.rs";

const P113: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Effective/Read.rs";

const P114: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Effective.rs";

const P115: &str =
	"Element/Rest/Configuration/Source/Configuration/Request/Profile.rs";

const P116: &str = "Element/Rest/Configuration/Source/Configuration/Request.rs";

const P117: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Bundle.rs";

const P118: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Generate.rs";

const P119: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/NLS.rs";

const P120: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Parse.rs";

const P121: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Transform.rs";

const P122: &str =
	"Element/Rest/Configuration/Source/Configuration/Stage/Worker.rs";

const P123: &str = "Element/Rest/Configuration/Source/Configuration/Stage.rs";

const P124: &str = "Element/Rest/Configuration/Source/Configuration.rs";

const P125: &str =
	"Element/Rest/Configuration/Source/Configure/EditContext/Collector.rs";

const P126: &str = "Element/Rest/Configuration/Source/Configure/EditContext.rs";

const P127: &str =
	"Element/Rest/Configuration/Source/Configure/Terminal/Finder.rs";

const P128: &str = "Element/Rest/Configuration/Source/Configure/Terminal.rs";

const P129: &str = "Element/Rest/Configuration/Source/Configure.rs";

const P130: &str = "Element/Rest/Configuration/Source/Coordinate.rs";

const P131: &str = "Element/Rest/Configuration/Source/Declare.rs";

const P132: &str = "Element/Rest/Configuration/Source/Define/Folding/Const.rs";

const P133: &str =
	"Element/Rest/Configuration/Source/Define/Folding/Constant.rs";

const P134: &str = "Element/Rest/Configuration/Source/Define/Folding/Folder.rs";

const P135: &str = "Element/Rest/Configuration/Source/Define/Folding.rs";

const P136: &str =
	"Element/Rest/Configuration/Source/Define/Rewriting/Replacer.rs";

const P137: &str = "Element/Rest/Configuration/Source/Define/Rewriting.rs";

const P138: &str = "Element/Rest/Configuration/Source/Define.rs";

const P139: &str = "Element/Rest/Configuration/Source/Disable/Liveness.rs";

const P140: &str = "Element/Rest/Configuration/Source/Disable.rs";

const P141: &str = "Element/Rest/Configuration/Source/Exclude/Family.rs";

const P142: &str = "Element/Rest/Configuration/Source/Exclude/Pattern.rs";

const P143: &str = "Element/Rest/Configuration/Source/Exclude.rs";

const P144: &str = "Element/Rest/Configuration/Source/Export.rs";

const P145: &str = "Element/Rest/Configuration/Source/Expose/Accessor.rs";

const P146: &str = "Element/Rest/Configuration/Source/Expose/Patch/Anchors.rs";

const P147: &str = "Element/Rest/Configuration/Source/Expose/Patch.rs";

const P148: &str = "Element/Rest/Configuration/Source/Expose.rs";

const P149: &str = "Element/Rest/Configuration/Source/Extension/Browser.rs";

const P150: &str =
	"Element/Rest/Configuration/Source/Extension/Builtin/Cache.rs";

const P151: &str =
	"Element/Rest/Configuration/Source/Extension/Builtin/Gallery.rs";

const P152: &str =
	"Element/Rest/Configuration/Source/Extension/Builtin/Mode.rs";

const P153: &str = "Element/Rest/Configuration/Source/Extension/Builtin.rs";

const P154: &str = "Element/Rest/Configuration/Source/Extension/Catalog/Fn.rs";

const P155: &str = "Element/Rest/Configuration/Source/Extension/Catalog.rs";

const P156: &str =
	"Element/Rest/Configuration/Source/Extension/Compile/Esm_Syntax.rs";

const P157: &str = "Element/Rest/Configuration/Source/Extension/Compile.rs";

const P158: &str = "Element/Rest/Configuration/Source/Extension/Manifest.rs";

const P159: &str =
	"Element/Rest/Configuration/Source/Extension/Packages/Runtime_Edges.rs";

const P160: &str = "Element/Rest/Configuration/Source/Extension/Packages.rs";

const P161: &str =
	"Element/Rest/Configuration/Source/Extension/Tree_Archive.rs";

const P162: &str =
	"Element/Rest/Configuration/Source/Extension/Webview/Schema.rs";

const P163: &str = "Element/Rest/Configuration/Source/Extension/Webview.rs";

const P164: &str = "Element/Rest/Configuration/Source/Extension.rs";

const P165: &str = "Element/Rest/Configuration/Source/Fact/Analysis/Kinds.rs";

const P166: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Collector.rs";

const P167: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Entry.rs";

const P168: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Extract/Argument.rs";

const P169: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Extract/Index.rs";

const P170: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Extract/Key.rs";

const P171: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Extract.rs";

const P172: &str = "Element/Rest/Configuration/Source/Fact/Analysis/Match/Helper/Site_Collector.rs";

const P173: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Helper.rs";

const P174: &str = "Element/Rest/Configuration/Source/Fact/Analysis/Match.rs";

const P175: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Mine/Collector.rs";

const P176: &str = "Element/Rest/Configuration/Source/Fact/Analysis/Mine.rs";

const P177: &str = "Element/Rest/Configuration/Source/Fact/Analysis.rs";

const P178: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Channels.rs";

const P179: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Commands/Collector.rs";

const P180: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Commands.rs";

const P181: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Conditions/Collector.rs";

const P182: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Conditions.rs";

const P183: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Proxies.rs";

const P184: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Schemas/Collector/Shape.rs";

const P185: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Schemas/Collector/Text.rs";

const P186: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Schemas/Collector/Walk.rs";

const P187: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Schemas/Collector.rs";

const P188: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Schemas.rs";

const P189: &str = "Element/Rest/Configuration/Source/Fact/Declaration/Services/Names_Collector.rs";

const P190: &str =
	"Element/Rest/Configuration/Source/Fact/Declaration/Services.rs";

const P191: &str = "Element/Rest/Configuration/Source/Fact/Declaration.rs";

const P192: &str = "Element/Rest/Configuration/Source/Fact/Manifest.rs";

const P193: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Consts/Collector.rs";

const P194: &str = "Element/Rest/Configuration/Source/Fact/Member/Consts.rs";

const P195: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Enums/Collector.rs";

const P196: &str = "Element/Rest/Configuration/Source/Fact/Member/Enums.rs";

const P197: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Events/Collector.rs";

const P198: &str = "Element/Rest/Configuration/Source/Fact/Member/Events.rs";

const P199: &str =
	"Element/Rest/Configuration/Source/Fact/Member/Menus/Collector.rs";

const P200: &str = "Element/Rest/Configuration/Source/Fact/Member/Menus.rs";

const P201: &str =
	"Element/Rest/Configuration/Source/Fact/Member/StateFamilies/Collector.rs";

const P202: &str =
	"Element/Rest/Configuration/Source/Fact/Member/StateFamilies.rs";

const P203: &str = "Element/Rest/Configuration/Source/Fact/Member.rs";

const P204: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Config.rs";

const P205: &str = "Element/Rest/Configuration/Source/Fact/Scan/Cache/Key.rs";

const P206: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Record/Codec.rs";

const P207: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/Cache/Record.rs";

const P208: &str = "Element/Rest/Configuration/Source/Fact/Scan/Cache/Store.rs";

const P209: &str = "Element/Rest/Configuration/Source/Fact/Scan/Cache.rs";

const P210: &str = "Element/Rest/Configuration/Source/Fact/Scan/File.rs";

const P211: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Contract.rs";

const P212: &str = "Element/Rest/Configuration/Source/Fact/Scan/History/Git.rs";

const P213: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Replay.rs";

const P214: &str =
	"Element/Rest/Configuration/Source/Fact/Scan/History/Report.rs";

const P215: &str = "Element/Rest/Configuration/Source/Fact/Scan/History.rs";

const P216: &str = "Element/Rest/Configuration/Source/Fact/Scan/Merge.rs";

const P217: &str = "Element/Rest/Configuration/Source/Fact/Scan/Run.rs";

const P218: &str = "Element/Rest/Configuration/Source/Fact/Scan/Symbols.rs";

const P219: &str = "Element/Rest/Configuration/Source/Fact/Scan.rs";

const P220: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/ChannelCall/Collector.rs";

const P221: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/ChannelCall.rs";

const P222: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/Contribution.rs";

const P223: &str = "Element/Rest/Configuration/Source/Fact/Surface/IPCRendererUse/Collector.rs";

const P224: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/IPCRendererUse.rs";

const P225: &str = "Element/Rest/Configuration/Source/Fact/Surface/Schema.rs";

const P226: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/VSCodeAPI/Collector.rs";

const P227: &str =
	"Element/Rest/Configuration/Source/Fact/Surface/VSCodeAPI.rs";

const P228: &str = "Element/Rest/Configuration/Source/Fact/Surface.rs";

const P229: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Compatibility.rs";

const P230: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Constants.rs";

const P231: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs";

const P232: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Manifests.rs";

const P233: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs";

const P234: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Source.rs";

const P235: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Symbols.rs";

const P236: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Contribution.rs";

const P237: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Classify.rs";

const P238: &str = "Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Contract/WireRow.rs";

const P239: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Contract.rs";

const P240: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Parity.rs";

const P241: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Pattern.rs";

const P242: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims/Syntax.rs";

const P243: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims.rs";

const P244: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/Identity.rs";

const P245: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/LifecyclePhase/From.rs";

const P246: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/LifecyclePhase.rs";

const P247: &str = "Element/Rest/Configuration/Source/Fact/Upstream/PromptLocations/Spelling.rs";

const P248: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/PromptLocations.rs";

const P255: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/RouteShell.rs";

const P256: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs";

const P257: &str =
	"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema.rs";

const P258: &str = "Element/Rest/Configuration/Source/Fact/Upstream.rs";

const P259: &str = "Element/Rest/Configuration/Source/Fact.rs";

const P260: &str = "Element/Rest/Configuration/Source/Flavor.rs";

const P261: &str = "Element/Rest/Configuration/Source/Hoist.rs";

const P262: &str = "Element/Rest/Configuration/Source/Identity/Snapshot.rs";

const P263: &str = "Element/Rest/Configuration/Source/Identity/Space.rs";

const P264: &str = "Element/Rest/Configuration/Source/Identity.rs";

const P265: &str =
	"Element/Rest/Configuration/Source/Inline/Runtime/Contract.rs";

const P266: &str = "Element/Rest/Configuration/Source/Inline/Runtime/Helper.rs";

const P267: &str = "Element/Rest/Configuration/Source/Inline/Runtime.rs";

const P268: &str = "Element/Rest/Configuration/Source/Insert.rs";

const P269: &str = "Element/Rest/Configuration/Source/Layout/Default.rs";

const P270: &str = "Element/Rest/Configuration/Source/Layout.rs";

const P271: &str = "Element/Rest/Configuration/Source/Library.rs";

const P272: &str = "Element/Rest/Configuration/Source/Mangle/Collector.rs";

const P273: &str = "Element/Rest/Configuration/Source/Mangle.rs";

const P274: &str = "Element/Rest/Configuration/Source/Model/Fact.rs";

const P275: &str = "Element/Rest/Configuration/Source/Model/Plan/Projection.rs";

const P276: &str = "Element/Rest/Configuration/Source/Model/Plan/Read.rs";

const P277: &str = "Element/Rest/Configuration/Source/Model/Plan.rs";

const P278: &str = "Element/Rest/Configuration/Source/Model.rs";

const P279: &str = "Element/Rest/Configuration/Source/Modules/Alias.rs";

const P280: &str = "Element/Rest/Configuration/Source/Modules/Engines.rs";

const P281: &str = "Element/Rest/Configuration/Source/Modules/Manifest.rs";

const P282: &str = "Element/Rest/Configuration/Source/Modules/Peers.rs";

const P283: &str = "Element/Rest/Configuration/Source/Modules/Semver.rs";

const P284: &str = "Element/Rest/Configuration/Source/Modules.rs";

const P285: &str = "Element/Rest/Configuration/Source/NLS/Bundle.rs";

const P286: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Contract/Key.rs";

const P287: &str = "Element/Rest/Configuration/Source/NLS/Extract/Contract.rs";

const P288: &str = "Element/Rest/Configuration/Source/NLS/Extract/Helper.rs";

const P289: &str = "Element/Rest/Configuration/Source/NLS/Extract/Parse.rs";

const P290: &str = "Element/Rest/Configuration/Source/NLS/Extract/Read.rs";

const P291: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Keys.rs";

const P292: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Messages_Keys.rs";

const P293: &str =
	"Element/Rest/Configuration/Source/NLS/Extract/Visit/Module_Keys.rs";

const P294: &str = "Element/Rest/Configuration/Source/NLS/Extract/Visit.rs";

const P295: &str = "Element/Rest/Configuration/Source/NLS/Extract.rs";

const P296: &str = "Element/Rest/Configuration/Source/NLS/Metadata.rs";

const P297: &str = "Element/Rest/Configuration/Source/NLS/Replace/Contract.rs";

const P298: &str =
	"Element/Rest/Configuration/Source/NLS/Replace/Format/Number_Text.rs";

const P299: &str =
	"Element/Rest/Configuration/Source/NLS/Replace/Format/Pseudo.rs";

const P300: &str = "Element/Rest/Configuration/Source/NLS/Replace/Format.rs";

const P301: &str =
	"Element/Rest/Configuration/Source/NLS/Replace/Rewrite/Collector.rs";

const P302: &str = "Element/Rest/Configuration/Source/NLS/Replace/Rewrite.rs";

const P303: &str = "Element/Rest/Configuration/Source/NLS/Replace.rs";

const P304: &str = "Element/Rest/Configuration/Source/NLS.rs";

const P305: &str = "Element/Rest/Configuration/Source/Plan.rs";

const P306: &str = "Element/Rest/Configuration/Source/Policy/Schema.rs";

const P307: &str = "Element/Rest/Configuration/Source/Policy.rs";

const P308: &str =
	"Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Contract.rs";

const P309: &str =
	"Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Index.rs";

const P310: &str =
	"Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Read.rs";

const P311: &str = "Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Visit/Collector.rs";

const P312: &str =
	"Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint/Visit.rs";

const P313: &str =
	"Element/Rest/Configuration/Source/Prerequisite/ExtensionPoint.rs";

const P314: &str = "Element/Rest/Configuration/Source/Prerequisite/Proposal.rs";

const P315: &str = "Element/Rest/Configuration/Source/Prerequisite.rs";

const P316: &str =
	"Element/Rest/Configuration/Source/Reach/Explore/Classify.rs";

const P317: &str = "Element/Rest/Configuration/Source/Reach/Explore/Measure.rs";

const P318: &str = "Element/Rest/Configuration/Source/Reach/Explore/Output.rs";

const P319: &str =
	"Element/Rest/Configuration/Source/Reach/Explore/Topology.rs";

const P320: &str = "Element/Rest/Configuration/Source/Reach/Explore.rs";

const P321: &str = "Element/Rest/Configuration/Source/Reach/Query.rs";

const P322: &str =
	"Element/Rest/Configuration/Source/Reach/Support/Collector.rs";

const P323: &str = "Element/Rest/Configuration/Source/Reach/Support.rs";

const P324: &str = "Element/Rest/Configuration/Source/Reach.rs";

const P325: &str = "Element/Rest/Configuration/Source/Realize.rs";

const P326: &str = "Element/Rest/Configuration/Source/Receipt.rs";

const P327: &str = "Element/Rest/Configuration/Source/Reducer.rs";

const P328: &str = "Element/Rest/Configuration/Source/Replace/Literal.rs";

const P329: &str = "Element/Rest/Configuration/Source/Replace/Package.rs";

const P330: &str = "Element/Rest/Configuration/Source/Replace.rs";

const P331: &str =
	"Element/Rest/Configuration/Source/Rewrite/Ast/Placeholder.rs";

const P332: &str = "Element/Rest/Configuration/Source/Rewrite/Ast.rs";

const P333: &str = "Element/Rest/Configuration/Source/Rewrite/Contract.rs";

const P334: &str = "Element/Rest/Configuration/Source/Rewrite/Macro.rs";

const P335: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Asset/Matching.rs";

const P336: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Asset/Mounts.rs";

const P337: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Asset/Tests/Tests.rs";

const P338: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/Asset.rs";

const P339: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Builtin/Constants.rs";

const P340: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Builtin/Program.rs";

const P341: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Builtin/Result.rs";

const P342: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Builtin/Tests/Tests.rs";

const P343: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/Builtin.rs";

const P344: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/ExtHostAPIBinding.rs";

const P345: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Icon/Tests/Tests.rs";

const P346: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/Icon.rs";

const P347: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Search/Files.rs";

const P348: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Search/Tests/Tests.rs";

const P349: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/Search.rs";

const P350: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Static/Tests/Tests.rs";

const P351: &str = "Element/Rest/Configuration/Source/Rewrite/Pass/Static.rs";

const P352: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Telemetry/Tests/Tests.rs";

const P353: &str =
	"Element/Rest/Configuration/Source/Rewrite/Pass/Telemetry.rs";

const P354: &str = "Element/Rest/Configuration/Source/Rewrite/Pass.rs";

const P355: &str = "Element/Rest/Configuration/Source/Rewrite/Resource/Icon.rs";

const P356: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Loader/Collector.rs";

const P357: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Loader.rs";

const P358: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/OutputFolder.rs";

const P359: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Worker/Workers.rs";

const P360: &str =
	"Element/Rest/Configuration/Source/Rewrite/Resource/Worker.rs";

const P361: &str = "Element/Rest/Configuration/Source/Rewrite/Resource.rs";

const P362: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Drag/Scanning.rs";

const P363: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Drag/Tokens.rs";

const P364: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Drag.rs";

const P365: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Apply.rs";

const P366: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Contract.rs";

const P367: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Entry/Entries.rs";

const P368: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Entry/Optimizations.rs";

const P369: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Entry.rs";

const P370: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Live.rs";

const P371: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Phase.rs";

const P372: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table/Schema.rs";

const P373: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs";

const P374: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table.rs";

const P375: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Tests/Tests.rs";

const P376: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload.rs";

const P377: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Product/Tests/Tests.rs";

const P378: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Product.rs";

const P379: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Apply.rs";

const P380: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Boot/Programs.rs";

const P381: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Boot/Steps.rs";

const P382: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Boot.rs";

const P383: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Checkpoint.rs";

const P384: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Configure.rs";

const P385: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract/Effect.rs";

const P386: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Contract.rs";

const P387: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Enablement.rs";

const P388: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Marker.rs";

const P389: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Match/Matcher.rs";

const P390: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Match.rs";

const P391: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Render/Output.rs";

const P392: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Render/Scripts.rs";

const P393: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Render.rs";

const P394: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Substitute.rs";

const P395: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Worker.rs";

const P396: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Program.rs";

const P397: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Terminal/Matching.rs";

const P398: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Terminal/Tests/Tests.rs";

const P399: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Terminal/Transform.rs";

const P400: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Terminal.rs";

const P401: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Apply.rs";

const P402: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Contract.rs";

const P403: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Patch.rs";

const P404: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/ServiceWorker.rs";

const P405: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Tests/Support.rs";

const P406: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview/Tests/Tests.rs";

const P407: &str =
	"Element/Rest/Configuration/Source/Rewrite/Shapes/Webview.rs";

const P408: &str = "Element/Rest/Configuration/Source/Rewrite/Shapes.rs";

const P409: &str = "Element/Rest/Configuration/Source/Rewrite.rs";

const P410: &str = "Element/Rest/Configuration/Source/Schema/API/Params.rs";

const P411: &str = "Element/Rest/Configuration/Source/Schema/API.rs";

const P412: &str = "Element/Rest/Configuration/Source/Schema/Build.rs";

const P413: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Interface_Collector.rs";

const P414: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Languages_Collector.rs";

const P415: &str = "Element/Rest/Configuration/Source/Schema/Collect.rs";

const P416: &str =
	"Element/Rest/Configuration/Source/Schema/Fixture/Build/Type_References.rs";

const P417: &str = "Element/Rest/Configuration/Source/Schema/Fixture/Build.rs";

const P418: &str =
	"Element/Rest/Configuration/Source/Schema/Fixture/Feature.rs";

const P419: &str = "Element/Rest/Configuration/Source/Schema/Fixture/Text.rs";

const P420: &str = "Element/Rest/Configuration/Source/Schema/Fixture.rs";

const P421: &str = "Element/Rest/Configuration/Source/Schema/Inventory/Parse/Proxy_Collector.rs";

const P422: &str =
	"Element/Rest/Configuration/Source/Schema/Inventory/Parse.rs";

const P423: &str = "Element/Rest/Configuration/Source/Schema/Inventory.rs";

const P424: &str = "Element/Rest/Configuration/Source/Schema/Model.rs";

const P425: &str =
	"Element/Rest/Configuration/Source/Schema/Operation/Generation.rs";

const P426: &str =
	"Element/Rest/Configuration/Source/Schema/Operation/Signatures.rs";

const P427: &str = "Element/Rest/Configuration/Source/Schema/Operation.rs";

const P428: &str = "Element/Rest/Configuration/Source/Schema/Parse.rs";

const P429: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Names.rs";

const P430: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Parse/Protocol_Collector.rs";

const P431: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Parse.rs";

const P432: &str = "Element/Rest/Configuration/Source/Schema/Protocol/Shape.rs";

const P433: &str =
	"Element/Rest/Configuration/Source/Schema/Protocol/Signature.rs";

const P434: &str = "Element/Rest/Configuration/Source/Schema/Protocol.rs";

const P435: &str = "Element/Rest/Configuration/Source/Schema/Shape.rs";

const P436: &str = "Element/Rest/Configuration/Source/Schema/Sources.rs";

const P437: &str = "Element/Rest/Configuration/Source/Schema/Types/Parse.rs";

const P438: &str = "Element/Rest/Configuration/Source/Schema/Types.rs";

const P439: &str = "Element/Rest/Configuration/Source/Schema/Unified.rs";

const P440: &str = "Element/Rest/Configuration/Source/Schema.rs";

const P441: &str = "Element/Rest/Configuration/Source/Sequential.rs";

const P442: &str = "Element/Rest/Configuration/Source/Server/Build.rs";

const P443: &str = "Element/Rest/Configuration/Source/Server/Gate.rs";

const P444: &str = "Element/Rest/Configuration/Source/Server/Map.rs";

const P445: &str = "Element/Rest/Configuration/Source/Server/Polyfill.rs";

const P446: &str = "Element/Rest/Configuration/Source/Server/Product.rs";

const P447: &str = "Element/Rest/Configuration/Source/Server/Run/Fn.rs";

const P448: &str = "Element/Rest/Configuration/Source/Server/Run.rs";

const P449: &str = "Element/Rest/Configuration/Source/Server/Staging.rs";

const P450: &str =
	"Element/Rest/Configuration/Source/Server/Stylesheet/Prefixer/Normalise.rs";

const P451: &str =
	"Element/Rest/Configuration/Source/Server/Stylesheet/Prefixer.rs";

const P452: &str = "Element/Rest/Configuration/Source/Server/Stylesheet.rs";

const P453: &str = "Element/Rest/Configuration/Source/Server/Tree.rs";

const P454: &str = "Element/Rest/Configuration/Source/Server.rs";

const P455: &str = "Element/Rest/Configuration/Source/StaticBlock/Refs.rs";

const P456: &str = "Element/Rest/Configuration/Source/StaticBlock.rs";

const P457: &str = "Element/Rest/Configuration/Source/Strip/CSSInline.rs";

const P458: &str = "Element/Rest/Configuration/Source/Strip/SourceMap.rs";

const P459: &str = "Element/Rest/Configuration/Source/Strip.rs";

const P460: &str = "Element/Rest/Configuration/Source/Style/Compile.rs";

const P461: &str = "Element/Rest/Configuration/Source/Style.rs";

const P462: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Registry.rs";

const P463: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Scanner.rs";

const P464: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Schema.rs";

const P465: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Search.rs";

const P466: &str =
	"Element/Rest/Configuration/Source/Substitute/Contract/Service.rs";

const P467: &str = "Element/Rest/Configuration/Source/Substitute/Contract.rs";

const P468: &str = "Element/Rest/Configuration/Source/Substitute/Infer.rs";

const P469: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Contract.rs";

const P470: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Provider.rs";

const P471: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Tests/Tests.rs";

const P472: &str =
	"Element/Rest/Configuration/Source/Substitute/Install/Write.rs";

const P473: &str = "Element/Rest/Configuration/Source/Substitute/Install.rs";

const P474: &str =
	"Element/Rest/Configuration/Source/Substitute/Materialize.rs";

const P475: &str = "Element/Rest/Configuration/Source/Substitute/Select.rs";

const P476: &str = "Element/Rest/Configuration/Source/Substitute/Type.rs";

const P477: &str = "Element/Rest/Configuration/Source/Substitute.rs";

const P478: &str = "Element/Rest/Configuration/Source/Test/Build.rs";

const P479: &str = "Element/Rest/Configuration/Source/Test/Gate.rs";

const P480: &str = "Element/Rest/Configuration/Source/Test/Stage.rs";

const P481: &str = "Element/Rest/Configuration/Source/Test.rs";

const P482: &str = "Element/Rest/Configuration/Source/Worker/Bootstrap.rs";

const P483: &str = "Element/Rest/Configuration/Source/Worker/Detect.rs";

const P484: &str = "Element/Rest/Configuration/Source/Worker/Info.rs";

const P485: &str = "Element/Rest/Configuration/Source/Worker/Kind.rs";

const P486: &str = "Element/Rest/Configuration/Source/Worker.rs";

const P487: &str = "Element/Rest/Test/Apply/Support.rs";

const P488: &str = "Element/Rest/Test/Apply.rs";

const P489: &str = "Element/Rest/Test/Artifact/Inline.rs";

const P490: &str = "Element/Rest/Test/Artifact/Operation.rs";

const P491: &str = "Element/Rest/Test/Artifact/Support.rs";

const P492: &str = "Element/Rest/Test/Artifact.rs";

const P493: &str = "Element/Rest/Test/Codegen/Support.rs";

const P494: &str = "Element/Rest/Test/Codegen.rs";

const P495: &str = "Element/Rest/Test/Compile/Build.rs";

const P496: &str = "Element/Rest/Test/Compile/Bundle.rs";

const P497: &str = "Element/Rest/Test/Compile/Compiler.rs";

const P498: &str = "Element/Rest/Test/Compile/Configuration.rs";

const P499: &str = "Element/Rest/Test/Compile/Mangle.rs";

const P500: &str = "Element/Rest/Test/Compile/NLS.rs";

const P501: &str = "Element/Rest/Test/Compile/Worker.rs";

const P502: &str = "Element/Rest/Test/Compile.rs";

const P503: &str = "Element/Rest/Test/Configure/EditContext.rs";

const P504: &str = "Element/Rest/Test/Configure/Selected.rs";

const P505: &str = "Element/Rest/Test/Configure/Support.rs";

const P506: &str = "Element/Rest/Test/Configure/Terminal.rs";

const P507: &str = "Element/Rest/Test/Configure.rs";

const P508: &str = "Element/Rest/Test/Constants/Support.rs";

const P509: &str = "Element/Rest/Test/Constants.rs";

const P510: &str = "Element/Rest/Test/Coordinate.rs";

const P511: &str = "Element/Rest/Test/Declare.rs";

const P512: &str = "Element/Rest/Test/Define/Fn.rs";

const P513: &str = "Element/Rest/Test/Define/Folding.rs";

const P514: &str = "Element/Rest/Test/Define/Rewriting.rs";

const P515: &str = "Element/Rest/Test/Define/Rules.rs";

const P516: &str = "Element/Rest/Test/Define/Support.rs";

const P517: &str = "Element/Rest/Test/Define.rs";

const P518: &str = "Element/Rest/Test/Disable/Support.rs";

const P519: &str = "Element/Rest/Test/Disable.rs";

const P520: &str = "Element/Rest/Test/Drag/Support.rs";

const P521: &str = "Element/Rest/Test/Drag.rs";

const P522: &str = "Element/Rest/Test/EffectClaims.rs";

const P523: &str = "Element/Rest/Test/Effective/Support.rs";

const P524: &str = "Element/Rest/Test/Effective.rs";

const P525: &str = "Element/Rest/Test/Exclude/Content.rs";

const P526: &str = "Element/Rest/Test/Exclude/Family.rs";

const P527: &str = "Element/Rest/Test/Exclude/Path.rs";

const P528: &str = "Element/Rest/Test/Exclude/Pattern.rs";

const P529: &str = "Element/Rest/Test/Exclude.rs";

const P530: &str = "Element/Rest/Test/Explore.rs";

const P531: &str = "Element/Rest/Test/Extension.rs";

const P532: &str = "Element/Rest/Test/ExtensionPoint/Support.rs";

const P533: &str = "Element/Rest/Test/ExtensionPoint.rs";

const P534: &str = "Element/Rest/Test/Fact/Commands.rs";

const P535: &str = "Element/Rest/Test/Fact/Consts.rs";

const P536: &str = "Element/Rest/Test/Fact/Events.rs";

const P537: &str = "Element/Rest/Test/Fact/Match.rs";

const P538: &str = "Element/Rest/Test/Fact/Menus.rs";

const P539: &str = "Element/Rest/Test/Fact/Scan.rs";

const P540: &str = "Element/Rest/Test/Fact/Services.rs";

const P541: &str = "Element/Rest/Test/Fact.rs";

const P542: &str = "Element/Rest/Test/FactHistory/Support.rs";

const P543: &str = "Element/Rest/Test/FactHistory.rs";

const P544: &str = "Element/Rest/Test/FactScanCache.rs";

const P545: &str = "Element/Rest/Test/FactScanEnvironment/Support.rs";

const P546: &str = "Element/Rest/Test/FactScanEnvironment.rs";

const P547: &str = "Element/Rest/Test/FactSnapshot.rs";

const P548: &str = "Element/Rest/Test/Helper/Support.rs";

const P549: &str = "Element/Rest/Test/Helper.rs";

const P550: &str = "Element/Rest/Test/Hoist.rs";

const P551: &str = "Element/Rest/Test/Identity.rs";

const P552: &str = "Element/Rest/Test/Insert.rs";

const P553: &str = "Element/Rest/Test/LifecyclePhase.rs";

const P554: &str = "Element/Rest/Test/Match/Collectors/Channels.rs";

const P555: &str = "Element/Rest/Test/Match/Collectors/Enums.rs";

const P556: &str = "Element/Rest/Test/Match/Collectors/Mine.rs";

const P557: &str = "Element/Rest/Test/Match/Collectors/Proxies.rs";

const P558: &str = "Element/Rest/Test/Match/Collectors/Services.rs";

const P559: &str = "Element/Rest/Test/Match/Collectors.rs";

const P560: &str = "Element/Rest/Test/Match/Matchers/ExtensionPoints.rs";

const P561: &str = "Element/Rest/Test/Match/Matchers/Keybindings.rs";

const P562: &str = "Element/Rest/Test/Match/Matchers/Match.rs";

const P563: &str = "Element/Rest/Test/Match/Matchers/Menus.rs";

const P564: &str = "Element/Rest/Test/Match/Matchers.rs";

const P565: &str = "Element/Rest/Test/Match.rs";

const P566: &str = "Element/Rest/Test/Model/Support.rs";

const P567: &str = "Element/Rest/Test/Model.rs";

const P568: &str = "Element/Rest/Test/Patch/Fn.rs";

const P569: &str = "Element/Rest/Test/Patch/Refusal.rs";

const P570: &str = "Element/Rest/Test/Patch/Support.rs";

const P571: &str = "Element/Rest/Test/Patch.rs";

const P572: &str = "Element/Rest/Test/Pipeline/Support.rs";

const P573: &str = "Element/Rest/Test/Pipeline.rs";

const P574: &str = "Element/Rest/Test/Plan/Conflicts.rs";

const P575: &str = "Element/Rest/Test/Plan/Fn.rs";

const P576: &str = "Element/Rest/Test/Plan/Refusal.rs";

const P577: &str = "Element/Rest/Test/Plan/Support.rs";

const P578: &str = "Element/Rest/Test/Plan.rs";

const P579: &str = "Element/Rest/Test/Policy.rs";

const P580: &str = "Element/Rest/Test/Prerequisite/Support.rs";

const P581: &str = "Element/Rest/Test/Prerequisite.rs";

const P582: &str = "Element/Rest/Test/PromptLocations.rs";

const P583: &str = "Element/Rest/Test/Realize/Compose.rs";

const P584: &str = "Element/Rest/Test/Realize/Disable.rs";

const P585: &str = "Element/Rest/Test/Realize/Outcome.rs";

const P586: &str = "Element/Rest/Test/Realize/Replace.rs";

const P587: &str = "Element/Rest/Test/Realize/Sequential.rs";

const P588: &str = "Element/Rest/Test/Realize/StaticBlock.rs";

const P589: &str = "Element/Rest/Test/Realize/Strip.rs";

const P590: &str = "Element/Rest/Test/Realize/Substitute.rs";

const P591: &str = "Element/Rest/Test/Realize/Support.rs";

const P592: &str = "Element/Rest/Test/Realize.rs";

const P593: &str = "Element/Rest/Test/Receipt.rs";

const P594: &str = "Element/Rest/Test/Replace/Support.rs";

const P595: &str = "Element/Rest/Test/Replace.rs";

const P596: &str = "Element/Rest/Test/Rewrite/Program/Boot.rs";

const P597: &str = "Element/Rest/Test/Rewrite/Program/Checkpoint.rs";

const P598: &str = "Element/Rest/Test/Rewrite/Program/Drag.rs";

const P599: &str = "Element/Rest/Test/Rewrite/Program/Enablement.rs";

const P600: &str = "Element/Rest/Test/Rewrite/Program/Render.rs";

const P601: &str = "Element/Rest/Test/Rewrite/Program.rs";

const P602: &str = "Element/Rest/Test/Rewrite/Resource/Icon.rs";

const P603: &str = "Element/Rest/Test/Rewrite/Resource/Loader.rs";

const P604: &str = "Element/Rest/Test/Rewrite/Resource/OutputFolder.rs";

const P605: &str = "Element/Rest/Test/Rewrite/Resource/SecretStorage.rs";

const P606: &str = "Element/Rest/Test/Rewrite/Resource/TextAreaFocus.rs";

const P607: &str = "Element/Rest/Test/Rewrite/Resource/Worker.rs";

const P608: &str = "Element/Rest/Test/Rewrite/Resource.rs";

const P609: &str = "Element/Rest/Test/Rewrite/Support.rs";

const P610: &str = "Element/Rest/Test/Rewrite.rs";

const P611: &str = "Element/Rest/Test/RouteShell.rs";

const P612: &str = "Element/Rest/Test/Sequential/Support.rs";

const P613: &str = "Element/Rest/Test/Sequential.rs";

const P614: &str = "Element/Rest/Test/Server/Map.rs";

const P615: &str = "Element/Rest/Test/Server/Product.rs";

const P616: &str = "Element/Rest/Test/Server/Staging.rs";

const P617: &str = "Element/Rest/Test/Server/Support/Fixture.rs";

const P618: &str = "Element/Rest/Test/Server/Support.rs";

const P619: &str = "Element/Rest/Test/Server.rs";

const P620: &str = "Element/Rest/Test/Static.rs";

const P621: &str = "Element/Rest/Test/StaticBlock.rs";

const P622: &str = "Element/Rest/Test/Strip/CSS.rs";

const P623: &str = "Element/Rest/Test/Strip/CSSInline.rs";

const P624: &str = "Element/Rest/Test/Strip/SourceMap.rs";

const P625: &str = "Element/Rest/Test/Strip/Support.rs";

const P626: &str = "Element/Rest/Test/Strip.rs";

const P627: &str = "Element/Rest/Test/Style/Support.rs";

const P628: &str = "Element/Rest/Test/Style.rs";

const P629: &str = "Element/Rest/Test/StyleBundle/Support.rs";

const P630: &str = "Element/Rest/Test/StyleBundle.rs";

const P631: &str = "Element/Rest/Test/Substitute/Contract/Registry.rs";

const P632: &str = "Element/Rest/Test/Substitute/Contract/Validation.rs";

const P633: &str = "Element/Rest/Test/Substitute/Contract.rs";

const P634: &str = "Element/Rest/Test/Substitute/Install.rs";

const P635: &str = "Element/Rest/Test/Substitute/Materialize/Contract.rs";

const P636: &str = "Element/Rest/Test/Substitute/Materialize/Module.rs";

const P637: &str = "Element/Rest/Test/Substitute/Materialize/Specifier.rs";

const P638: &str = "Element/Rest/Test/Substitute/Materialize.rs";

const P639: &str = "Element/Rest/Test/Substitute/Support.rs";

const P640: &str = "Element/Rest/Test/Substitute.rs";

const P641: &str = "Element/Rest/Test/SubstituteInfer/Support.rs";

const P642: &str = "Element/Rest/Test/SubstituteInfer/Surface.rs";

const P643: &str = "Element/Rest/Test/SubstituteInfer/Verify.rs";

const P644: &str = "Element/Rest/Test/SubstituteInfer.rs";

const P645: &str = "Element/Rest/Test/SubstituteSelect/Support.rs";

const P646: &str = "Element/Rest/Test/SubstituteSelect.rs";

const P647: &str = "Element/Rest/Test/SurfaceFact/Schema.rs";

const P648: &str = "Element/Rest/Test/SurfaceFact/Support.rs";

const P649: &str = "Element/Rest/Test/SurfaceFact/Surface.rs";

const P650: &str = "Element/Rest/Test/SurfaceFact.rs";

const P651: &str = "Element/Rest/Test/TauriConfig.rs";

const P652: &str = "Element/Rest/Test/TestBuild.rs";

const P653: &str = "Element/Rest/Test/Watch.rs";

const P654: &str = "Element/Rest/Test/WatchAtlas/Support.rs";

const P655: &str = "Element/Rest/Test/WatchAtlas.rs";

const P656: &str = "Element/Rest/Test/WatchLive.rs";

const P657: &str = "Element/Rest/Test/WatchMachine/Support.rs";

const P658: &str = "Element/Rest/Test/WatchMachine.rs";

const P659: &str =
	"Element/Rest/Configuration/Source/Fact/Analysis/Match/Target.rs";

const P660: &str = "Element/Rest/Configuration/Source/Fact/Upstream/Schema.rs";

const P661: &str =
	"Element/Rest/Configuration/Source/Schema/Collect/Target_Collector.rs";

const P662: &str = "Element/Rest/Configuration/Source/Server/Dependency.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1,

		Modules: &["Hash", "Tests"],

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

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P4,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P5,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P6,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P7,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P8,

		Modules: &[],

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

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P11,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P12,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P13,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P14,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P15,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P16,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P17,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P18,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P19,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P20,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P21,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P22,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P23,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P24,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P25,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P26,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P27,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P28,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P29,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P30,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P31,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P32,

		Modules: &["tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P33,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P34,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P35,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P36,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P37,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P38,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P39,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P40,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P41,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P42,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P43,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P44,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P45,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P46,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P47,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P48,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P49,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P50,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P51,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P52,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P53,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P54,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P55,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P56,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P57,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P58,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P59,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P60,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P61,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P62,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P63,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P64,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P65,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P66,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P67,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P68,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P69,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P70,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P71,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P72,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P73,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P74,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P75,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P76,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P77,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P78,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P79,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P80,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P81,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P82,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P83,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P84,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P85,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P86,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P87,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P88,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P89,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P90,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P91,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P92,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P93,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P94,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P95,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P96,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P97,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P98,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P99,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P100,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P101,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P102,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P103,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P104,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P105,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P106,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P107,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P108,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P109,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P110,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P111,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P112,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P113,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P114,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P115,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P116,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P117,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P118,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P119,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P120,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P121,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P122,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P123,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P124,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P125,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P126,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P127,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P128,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P129,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P130,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P131,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P132,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P133,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P134,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P135,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P136,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P137,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P138,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P139,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P140,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P141,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P142,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P143,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P144,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P145,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P146,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P147,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P148,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P149,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P150,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P151,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P152,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P153,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P154,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P155,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P156,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P157,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P158,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P159,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P160,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P161,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P162,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P163,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P164,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P165,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P166,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P167,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P168,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P169,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P170,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P171,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P172,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P173,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P174,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P175,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P176,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P177,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P178,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P179,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P180,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P181,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P182,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P183,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P184,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P185,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P186,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P187,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P188,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P189,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P190,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P191,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P192,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P193,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P194,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P195,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P196,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P197,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P198,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P199,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P200,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P201,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P202,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P203,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P204,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P205,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P206,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P207,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P208,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P209,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P210,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P211,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P212,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P213,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P214,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P215,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P216,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P217,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P218,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P219,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P220,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P221,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P222,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P223,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P224,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P225,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P226,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P227,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P228,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P229,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P230,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P231,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P232,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P233,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P234,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P235,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P236,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P237,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P238,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P239,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P240,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P241,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P242,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P243,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P244,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P245,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P246,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P247,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P248,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P255,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P256,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P257,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P258,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P259,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P260,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P261,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P262,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P263,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P264,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P265,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P266,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P267,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P268,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P269,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P270,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P271,

		Modules: &["Classify", "Inline"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P272,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P273,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P274,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P275,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P276,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P277,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P278,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P279,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P280,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P281,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P282,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P283,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P284,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P285,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P286,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P287,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P288,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P289,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P290,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P291,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P292,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P293,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P294,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P295,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P296,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P297,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P298,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P299,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P300,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P301,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P302,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P303,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P304,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P305,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P306,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P307,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P308,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P309,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P310,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P311,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P312,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P313,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P314,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P315,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P316,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P317,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P318,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P319,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P320,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P321,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P322,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P323,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P324,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P325,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P326,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P327,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P328,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P329,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P330,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P331,

		Modules: &["tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P332,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P333,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P334,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P335,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P336,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P337,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P338,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P339,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P340,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P341,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P342,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P343,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P344,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P345,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P346,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P347,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P348,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P349,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P350,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P351,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P352,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P353,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P354,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P355,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P356,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P357,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P358,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P359,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P360,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P361,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P362,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P363,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P364,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P365,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P366,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P367,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P368,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P369,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P370,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P371,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P372,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P373,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P374,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P375,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P376,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P377,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P378,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P379,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P380,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P381,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P382,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P383,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P384,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P385,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P386,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P387,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P388,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P389,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P390,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P391,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P392,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P393,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P394,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P395,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P396,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P397,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P398,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P399,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P400,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P401,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P402,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P403,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P404,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P405,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P406,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P407,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P408,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P409,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P410,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P411,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P412,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P413,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P414,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P415,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P416,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P417,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P418,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P419,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P420,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P421,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P422,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P423,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P424,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P425,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P426,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P427,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P428,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P429,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P430,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P431,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P432,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P433,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P434,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P435,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P436,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P437,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P438,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P439,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P440,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P441,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P442,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P443,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P444,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P445,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P446,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P447,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P448,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P449,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P450,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P451,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P452,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P453,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P454,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P455,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P456,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P457,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P458,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P459,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P460,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P461,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P462,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P463,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P464,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P465,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P466,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P467,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P468,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P469,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P470,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P471,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P472,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P473,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P474,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P475,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P476,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P477,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P478,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P479,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P480,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P481,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P482,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P483,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P484,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P485,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P486,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P487,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P488,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P489,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P490,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P491,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P492,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P493,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P494,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P495,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P496,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P497,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P498,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P499,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P500,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P501,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P502,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P503,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P504,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P505,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P506,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P507,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P508,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P509,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P510,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P511,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P512,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P513,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P514,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P515,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P516,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P517,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P518,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P519,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P520,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P521,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P522,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P523,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P524,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P525,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P526,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P527,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P528,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P529,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P530,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P531,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P532,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P533,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P534,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P535,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P536,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P537,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P538,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P539,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P540,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P541,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P542,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P543,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P544,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P545,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P546,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P547,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P548,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P549,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P550,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P551,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P552,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P553,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P554,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P555,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P556,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P557,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P558,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P559,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P560,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P561,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P562,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P563,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P564,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P565,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P566,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P567,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P568,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P569,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P570,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P571,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P572,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P573,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P574,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P575,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P576,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P577,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P578,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P579,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P580,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P581,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P582,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P583,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P584,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P585,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P586,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P587,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P588,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P589,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P590,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P591,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P592,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P593,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P594,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P595,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P596,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P597,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P598,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P599,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P600,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P601,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P602,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P603,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P604,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P605,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P606,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P607,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P608,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P609,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P610,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P611,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P612,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P613,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P614,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P615,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P616,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P617,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P618,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P619,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P620,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P621,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P622,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P623,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P624,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P625,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P626,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P627,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P628,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P629,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P630,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P631,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P632,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P633,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P634,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P635,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P636,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P637,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P638,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P639,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P640,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P641,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P642,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P643,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P644,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P645,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P646,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P647,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P648,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P649,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P650,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P651,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P652,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P653,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P654,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P655,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P656,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P657,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P658,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P659,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P660,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P661,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P662,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
];
