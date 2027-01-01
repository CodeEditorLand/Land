//! # LibraryStore::Test::Freeze::platform_flags_follow_the_build_target: platform flags follow the build target
//!
//! ## Contract
//!
//! - `Target::Fn` resolves native, web, worker, Node and Electron targets from
//!   the build environment.
//! - `Values::Fn` derives the flag names from `platform.ts` text and evaluates
//!   them for the target; unknown expressions are skipped, missing core flags
//!   are refused.
//! - `Rows::Fn` emits digested `Platform` rows keyed by the variant.
//! - `PlatformFreeze` is callable through `Hosted::Derivation::Machine` and
//!   renders a certificate artifact.

use bbtree::unsync::BBTreeMap;

use Hosted::Derivation::{Cache, Machine};

use LibraryStore::Build::Freeze::Platform::{
	Derivation::{Input, PlatformFreeze},
	Rows,
	Target::Target,
	Values,
};

const Sample:&str = "export const LANGUAGE_DEFAULT = 'en';
let _isWindows = false;
let _isNative = false;
let _isWeb = false;
export const enum Platform { Web, Mac, Linux, Windows }
export const isWindows = _isWindows;
export const isMacintosh = _isMacintosh;
export const isLinux = _isLinux;
export const isNative = _isNative;
export const isElectron = _isElectron;
export const isWeb = _isWeb;
export const isWebWorker = (_isWeb && typeof $globalThis.importScripts === 'function');
export const isChrome = !!(userAgent && userAgent.indexOf('Chrome') >= 0);
export const isFuture = _isWeb && _isWindows;
export const platform = _platform;
";

fn Env(Pairs:&[(&str, &str)]) -> BBTreeMap<String, String> {

	Pairs
		.iter()
		.map(|(Key, Value)| ((*Key).to_string(), (*Value).to_string()))
		.collect()
}

fn Flag<'a>(Flags:&'a [Values::Flag], Key:&str) -> Option<&'a Values::Flag> {

	Flags.iter().find(|Each| Each.Key == Key)
}

#[test]
fn native_target_freezes_native_branch() {

	let Target = Target::Fn(&Env(&[
		("Product", "Desktop"),

		("Variant", "Mountain"),

		("PlatformOS", "windows"),
	]));

	assert_eq!(Target.OS, "windows");

	assert_eq!(Target.Host, "native");

	assert!(Target.Native && !Target.Web && !Target.Electron);

	let Flags =
		Values::Fn(Some(Sample), &Target, "IWTNMMMMMM").expect("derive");

	assert_eq!(Flag(&Flags, "isWindows").expect("isWindows").Value, true);

	assert_eq!(Flag(&Flags, "isMacintosh").expect("isMacintosh").Value, false);

	assert_eq!(Flag(&Flags, "isLinux").expect("isLinux").Value, false);

	assert_eq!(Flag(&Flags, "isNative").expect("isNative").Value, true);

	assert_eq!(Flag(&Flags, "isElectron").expect("isElectron").Value, false);

	assert_eq!(Flag(&Flags, "isWeb").expect("isWeb").Value, false);

	assert_eq!(Flag(&Flags, "isWebWorker").expect("isWebWorker").Value, false);

	assert_eq!(Flag(&Flags, "isChrome").expect("isChrome").Value, false);

	assert_eq!(Flag(&Flags, "isFuture").expect("isFuture").Value, false);

	assert_eq!(
		Flag(&Flags, "isWindows").expect("isWindows").Derivation,

		"host/windows"
	);

	assert!(Flag(&Flags, "platform").is_none(), "non-boolean export skipped");
}

#[test]
fn web_target_freezes_web_branch() {

	let Target =
		Target::Fn(&Env(&[("Variant", "Browser"), ("PlatformOS", "linux")]));

	assert_eq!(Target.Host, "web");

	assert!(Target.Web && !Target.Native && !Target.Worker);

	let Flags =
		Values::Fn(Some(Sample), &Target, "IWTNMMMMMM").expect("derive");

	assert_eq!(Flag(&Flags, "isLinux").expect("isLinux").Value, true);

	assert_eq!(Flag(&Flags, "isWeb").expect("isWeb").Value, true);

	assert_eq!(Flag(&Flags, "isNative").expect("isNative").Value, false);

	assert_eq!(Flag(&Flags, "isElectron").expect("isElectron").Value, false);

	assert_eq!(Flag(&Flags, "isWebWorker").expect("isWebWorker").Value, false);

	assert_eq!(Flag(&Flags, "isFuture").expect("isFuture").Value, false);

	assert!(
		Flag(&Flags, "isChrome").is_none(),

		"a web user-agent probe is not decidable without the browser"
	);

	assert_eq!(Target.Label(), "web/linux");
}

#[test]
fn worker_and_electron_targets_are_distinct() {

	let Worker = Target::Fn(&Env(&[
		("LandPreset", "Worker"),

		("Variant", "Mountain"),

		("Product", "Static"),

		("PlatformOS", "linux"),
	]));

	assert_eq!(Worker.Host, "worker");

	assert!(Worker.Web && Worker.Worker && !Worker.Native);

	let Worker_Flags =
		Values::Fn(Some(Sample), &Worker, "IWTNMMMMMM").expect("derive");

	assert_eq!(
		Flag(&Worker_Flags, "isWebWorker").expect("isWebWorker").Value,

		true
	);

	assert_eq!(Flag(&Worker_Flags, "isWeb").expect("isWeb").Value, true);

	let Electron =
		Target::Fn(&Env(&[("Electron", "true"), ("PlatformOS", "windows")]));

	assert_eq!(Electron.Host, "electron");

	assert!(Electron.Native && Electron.Electron && !Electron.Web);

	let Electron_Flags =
		Values::Fn(Some(Sample), &Electron, "IWTNMMMMMM").expect("derive");

	assert_eq!(
		Flag(&Electron_Flags, "isElectron").expect("isElectron").Value,

		true
	);

	assert_eq!(
		Flag(&Electron_Flags, "isNative").expect("isNative").Value,

		true
	);

	assert_eq!(Electron.Label(), "electron/windows");

	// `WorkerBrowser` is a browser page with a worker extension host, not a
	// worker runtime; `Headless` is the Node server tree.
	let Worker_Browser = Target::Fn(&Env(&[
		("LandPreset", "WorkerBrowser"),

		("Variant", "Bundled/Browser"),

		("Product", "Static"),
	]));

	assert_eq!(Worker_Browser.Host, "web");

	assert!(Worker_Browser.Web && !Worker_Browser.Worker);

	let Headless = Target::Fn(&Env(&[
		("LandPreset", "Headless"),

		("Variant", "Node"),

		("Product", "ExtensionHost"),
	]));

	assert_eq!(Headless.Host, "node");

	assert!(Headless.Native && !Headless.Web);
}

#[test]
fn node_product_takes_the_native_branch() {

	let Node =
		Target::Fn(&Env(&[("Product", "Server"), ("PlatformOS", "linux")]));

	assert_eq!(Node.Host, "node");

	assert!(Node.Native && !Node.Web && !Node.Electron);

	let Flags = Values::Fn(Some(Sample), &Node, "IWTNMMMMMM").expect("derive");

	assert_eq!(Flag(&Flags, "isNative").expect("isNative").Value, true);

	assert_eq!(Flag(&Flags, "isWeb").expect("isWeb").Value, false);

	assert_eq!(Node.Label(), "host/linux");
}

#[test]
fn missing_core_flag_is_refused() {

	let Target = Target::Fn(&Env(&[("PlatformOS", "windows")]));

	let Incomplete = "export const isWindows = _isWindows;
export const isMacintosh = _isMacintosh;
export const isLinux = _isLinux;
export const isElectron = _isElectron;
export const isWeb = _isWeb;
";

	let Error = Values::Fn(Some(Incomplete), &Target, "V")
		.expect_err("missing isNative must refuse");

	assert!(Error.contains("isNative"), "error names the flag: {Error}");
}

#[test]
fn missing_source_emits_eleven_host_flags() {

	let Target = Target::Fn(&Env(&[("PlatformOS", "windows")]));

	let Flags = Values::Fn(None, &Target, "V").expect("fallback");

	assert_eq!(Flags.len(), 11);

	assert_eq!(Flag(&Flags, "isWindows").expect("isWindows").Value, true);

	assert_eq!(Flag(&Flags, "isMacintosh").expect("isMacintosh").Value, false);

	assert_eq!(Flag(&Flags, "isNative").expect("isNative").Value, true);
}

#[test]
fn rows_carry_digest_variant_and_kind() {

	let Rows = Rows::Fn(None, "IWTNMMMMMM", &[]).expect("rows");

	assert_eq!(Rows.len(), 11);

	for Row in &Rows {
		assert_eq!(Row.Kind, "Platform");

		assert_eq!(Row.Target, "vs/base/common/platform");

		assert_eq!(Row.Variant, "IWTNMMMMMM");

		assert_eq!(
			Row.ID,

			format!("IWTNMMMMMM/Platform/vs/base/common/platform/{}", Row.Key)
		);

		assert_eq!(
			Row.Digest,

			LibraryStore::Build::Freeze::Digest_For::Fn(Row)
		);
	}
}

#[test]
fn domain_is_callable_through_shared_machine() {

	let Root = TestSupport::Scratch::File::Fn(
		"land-platform-freeze",

		"absent-root",

		"",
	);

	let Input = Input {
		Root,

		Variant:"V".to_string(),

		Env:Env(&[("PlatformOS", "windows")]),
	};

	let Machine = Machine::New();

	let First =
		Machine.Derive::<PlatformFreeze>(&Input).expect("first derivation");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(First.Value.Flags.len(), 11);

	assert!(First.Value.Source.is_none());

	let Second =
		Machine.Derive::<PlatformFreeze>(&Input).expect("cached derivation");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	let Other = Input {
		Root:Input.Root.clone(),

		Variant:Input.Variant.clone(),

		Env:Env(&[("PlatformOS", "macos")]),
	};

	let Different =
		Machine.Derive::<PlatformFreeze>(&Other).expect("other target");

	assert_ne!(Different.Key, First.Key);

	let Artifacts = <PlatformFreeze as Hosted::Derivation::Domain>::Artifacts(
		&Input,

		&First.Value,
	);

	assert_eq!(Artifacts.len(), 1);

	assert!(
		Artifacts[0].Path.ends_with(
			".config/land/generated/platform-freeze/Certificate.json"
		),

		"certificate path: {}",

		Artifacts[0].Path.display()
	);

	let Parsed = Hosted::Certificate::Parse(&Artifacts[0].Text)
		.expect("canonical certificate");

	assert_eq!(Parsed.Schema, "Land.Certificate/1");

	assert_eq!(Parsed.Domain, "Store.Freeze.Platform");

	assert_eq!(Parsed.Generator, "Store.Build.Freeze.Platform");

	assert_eq!(Parsed.Version, "1");

	assert_eq!(Parsed.Key, First.Key);

	assert_eq!(Parsed.Key, Parsed.Input);

	assert!(Parsed.Key.Is_Canonical());

	assert_eq!(Parsed.Policy, "BuildOnly");

	assert!(!Parsed.Regen.is_empty());

	assert_eq!(Parsed.Inputs.len(), 1);

	assert_eq!(Parsed.Inputs[0].Kind, "Missing");

	assert!(
		Parsed
			.Metadata
			.get("Flags")
			.and_then(serde_json::Value::as_array)
			.is_some_and(|Each| Each.len() == 11)
	);

	assert_eq!(
		Parsed
			.Metadata
			.get("Counts")
			.and_then(|Each| Each.get("Flags"))
			.and_then(serde_json::Value::as_u64),

		Some(11)
	);

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}

#[test]
fn large_platform_source_is_streamed_through_scan_text() {

	let Root = TestSupport::Scratch::Dir::Fn("land-platform-freeze-large", "root");

	let At = Root.join(Rows::SourcePath);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).expect("parents");
	}

	let Padding = "x".repeat(200_000);

	std::fs::write(&At, format!("// {Padding}\n{Sample}")).expect("write platform.ts");

	let Input = Input {
		Root:Root.clone(),

		Variant:"V".to_string(),

		Env:Env(&[("PlatformOS", "windows")]),
	};

	let Output =
		PlatformFreeze::Compute(&Input).expect("compute large platform source");

	assert_eq!(Flag(&Output.Flags, "isWindows").expect("isWindows").Value, true);

	assert!(Output.Source.is_some());

	assert!(Output.Source_Digest.is_some());

	TestSupport::Scratch::Clean::Fn(&Root);
}
