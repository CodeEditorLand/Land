# CLI Standard

Every binary in [`Land`][Land] 🏞️ presents one command-line shape: a clap-derive
parser tree, PascalCase verbs and flags, one verb enum matched exhaustively by
one dispatcher. `Element/Maintain` is the canonical implementation; every other
binary (`Element/*`, `Substrate/Store`, `Container/*`) conforms to it.

This document is the contract for that shape: the files, the spellings, the flag
vocabulary, the help text and the README tutorial section. Where this document
and a binary disagree, the binary is a defect.

---

## Table of Contents 📑

1. [The Tree](#the-tree)
2. [Spelling](#spelling)
3. [Verb Grammar](#verb-grammar)
4. [Dispatch and Errors](#dispatch-and-errors)
5. [Help and Version](#help-and-version)
6. [Tutorials](#tutorials)
7. [Tests](#tests)
8. [Migration Checklist](#migration-checklist)
9. [Inventory](#inventory)

---

## The Tree 📟

One binary owns one `CLI` module beside the crate's entry point. The module has
four responsibilities, whether they live in flat files or grouped
subdirectories:

- **Root** - `#[derive(Parser)] struct Struct`: the program name and its one
  verb
- **Verb** - `#[derive(Subcommand)] enum Enum`: the closed verb set
- **Run** - the one dispatcher
- **Version** - the version line

The common flat layout:

```
Configuration/Source/
├── Main.rs            # parse, dispatch, report
└── CLI/
    ├── Root.rs        # #[derive(Parser)] struct Struct - the program name and its one verb
    ├── Verb.rs        # #[derive(Subcommand)] enum Enum - the closed verb set
    ├── Run.rs         # pub fn Fn(Verb: Option<Enum>) -> Type<()> - the one dispatcher
    └── Version.rs     # pub const Identity: &str - the version line
```

Some crates group the same responsibilities under subdirectories:

- `Element/Rest/Configuration/Source/CLI/Parser/{Root,Verb,Version}.rs` and
  `Element/Rest/Configuration/Source/CLI/Run/Fn.rs`
- `Element/Maintain/Configuration/Source/CLI/Version/{Identity,Record}.rs` and
  `Element/Maintain/Configuration/Source/CLI/Run/Contract/Dispatch.rs`
- `Substrate/Store/Source/Runtime/CLI/{Root,Verb,Run,Version}.rs`

The responsibilities and contracts are the same; only the file paths differ. A
crate whose binary lives under `Source/` uses `Source/CLI/` instead of
`Configuration/Source/CLI/`. In the Inventory table below, `CLI/...` names are
relative to the binary's `Configuration/Source/CLI/` or `Source/CLI/` directory.

- **`Root.rs`** declares `Struct` with one field:
  `#[command(subcommand)] Verb: Option<CLI::Verb::Enum>`. The `#[command(...)]`
  attribute carries `name` (the binary name), `version`
  (`crate::CLI::Version::Identity::Const` or
  `crate::CLI::Parser::Version::Identity`) and `about` (one sentence). It holds
  no flag fields: flags belong to the verb that reads them.
- **`Verb.rs`** declares `Enum` with one variant per verb. Every variant carries
  `#[command(name = "...")]`, every long flag carries `#[arg(long = "...")]`,
  every value enum variant carries `#[value(name = "...")]`. No `rename_all`, no
  derived spelling. Every long flag also carries a lowercase alias; see
  [Spelling](#spelling).
- **`Run.rs`** declares `Fn(Verb: Option<Enum>) -> Type<()>` and matches the
  enum exhaustively, without a wildcard. A new variant is a compile error until
  it has a dispatch arm. `Fn` is `async` when the verbs await.
- **`Version.rs`** declares `Identity`. Where the crate's build script emits
  `LAND_BUILD_IDENTITY`, `Identity` is `env!("LAND_BUILD_IDENTITY")`; otherwise
  it is `env!("CARGO_PKG_VERSION")`.
- **`Main.rs`** parses once and dispatches once:

```rust
fn main() {
	let Parsed = CLI::Root::Struct::parse();

	match CLI::Run::Fn(Parsed.Verb) {
		Ok(()) => {},

		Err(Cause) => {
			eprintln!("Error: {}", Cause);

			std::process::exit(1);
		},
	}
}
```

`Main.rs` holds nothing else: no second verb table, no mode detection, no
argument parsing.

### The Absent Verb

`Root::Struct` makes the verb optional, so a bare invocation parses to `None`.
`Run::Fn(None)` either returns `Ok(())` and does nothing (the
[`Maintain`][Maintain] 💪🏻 shape), maps to the daemon start (the [`Air`][Air] 🪁
shape), or dispatches the binary's declared default verb ([`Rest`][Rest] ⛱️ runs
`Walk`, [`Exchange`][Exchange] 🔁 runs `Summary`). A default verb is named in
the `Run::Fn` header and has its own variant; it is never inferred from flags
left at the root.

---

## Spelling 🔤

- **Commands, long flags and value-enum variants are PascalCase**, written out
  in explicit `#[command(name = "...")]`, `#[arg(long = "...")]` and
  `#[value(name = "...")]` attributes. A clap upgrade cannot rename the surface.
- **Acronyms are cased as words**: `VSCode`, `TypeCheck`, `SkipLibCheck`,
  `DryRun`, `Out`, `JSON`. Multi-word names keep every word capitalized:
  `--By-Crate`, `--UseDefineForClassFields`.
- **Lowercase flag aliases are accepted.** Every long flag carries a lowercase
  alias, and a hyphenated form where the name has multiple words:
  `--Profile`/`--profile`, `--DryRun`/`--dryrun`/`--dry-run`,
  `--SkipLibCheck`/`--skiplibcheck`/`--skip-lib-check`,
  `--By-Crate`/`--by-crate`. Some aliases are visible (`--Tree`/`--tree`); most
  are hidden from `--help`. The canonical spelling in `--help` and in
  documentation is PascalCase. Command names (verbs) do not carry aliases.
- **Short flags** exist only where the letter is stable and unambiguous:
  `-p`/`--Profile`, `-c`/`--Config`, `-v`/`--Verbose`, `-h`/`--Help`,
  `-V`/`--Version`. A short flag never replaces the long spelling.
- **External contracts are pinned.** Environment variables, JSON keys, file
  formats, schema ids and the arguments of external tools keep their shipped
  spelling. Only the binary's own command surface is PascalCase.
- **No lowercase command names.** A lowercase verb is refused by the parser;
  only the flag aliases above are accepted.

---

## Verb Grammar 🧭

```
<Binary> <Verb> [<Operation>] [--Flag <Value>]...
```

- **Verb** - a PascalCase subcommand naming what the binary does
  (`Rest Compile`, `Air Status`, `Store Publish`, `Exchange Publish`,
  `Maintain Repository`). One verb per action; nested subcommands are flattened
  into one level (`Air Config Get` is `Air Config` with a `Get` operation, not a
  sub-subcommand).
- **Operation** - the verb's first positional argument when the verb dispatches
  a closed set of operations: `#[arg(value_enum)] Operation: <Enum>`. It is
  required when the verb has no default (`Maintain Repository Status`) and
  optional when it has one, with the default named in the doc comment
  (`Maintain Update` -> `Apply`, `Maintain Documentation` -> `Render`,
  [`Exchange`][Exchange] 🔁 -> `Summary`). The operation is positional;
  `--Operation` does not exist.
- **Subject** - at most one positional argument beyond the operation, for a
  required identity the verb names (`Maintain Ignore <Motif>`,
  `Maintain Promote <ID>`). Every path, store, output, mode, filter and limit is
  a named flag. No positional paths.
- **Boolean flags** are `SetTrue` and take no value. Repeatable lists use
  `Vec<String>` with `value_delimiter = ','` where a comma list is natural
  (`--Only Rust,Prettier`) and a repeated flag where order or structure matters
  (`--Property KEY=VALUE`).

### Standard Flags

The same name carries the same meaning in every binary. A verb that needs one of
these uses this spelling, not a synonym.

| Flag               | Meaning                                                             |
| ------------------ | ------------------------------------------------------------------- |
| `--DryRun`         | Print the plan and change nothing                                   |
| `--Check`          | Fail when the tree or artefact differs from what would be written   |
| `--Apply`          | Perform the change a plan described                                 |
| `--Out <PATH>`     | Where to write the result                                           |
| `--Path <PATH>`    | The input file or directory the verb acts on                        |
| `--At <ADDRESS>`   | A tree-relative address                                             |
| `--Root <PATH>`    | The tree root the verb resolves against                             |
| `--Tree`           | Act on the whole tree, not only the current directory or repository |
| `--Store <PATH>`   | The knowledge store path                                            |
| `--Element <NAME>` | The Element named                                                   |
| `--Kind <KIND>`    | Artefact kind: `Tree`, `Pages`, `File`, `Sidecar`                   |
| `--Variant <NAME>` | The product variant; for `Maintain Build`, one shell variant        |
| `--Name <NAME>`    | A name the operation takes (branch, profile, organisation)          |
| `--Profile <NAME>` | The build profile                                                   |
| `--Config <PATH>`  | The configuration file the verb reads                               |
| `--Verbose`        | Print every resolved value                                          |
| `--Force`          | Override a refusal the verb would otherwise make                    |
| `--JSON`           | Emit machine-readable JSON on standard output                       |

### Build Flags

`Maintain Build` and `Maintain Run` add the configuration-driven build surface:

| Flag                   | Meaning                                                                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `--Variant <NAME>`     | Build one shell variant by name, or a flavor expression (`RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Reactor`, joined by `+`) |
| `--Flavor <NAME>`      | Select flavor overlays, joined by `+`; mutually exclusive overlays are refused                                                 |
| `--Profile <NAME>`     | Select a build profile                                                                                                         |
| `--Workbench <NAME>`   | Override the workbench type                                                                                                    |
| `--NodeVersion <VER>`  | Override the `Node.js` version                                                                                                 |
| `--Environment <NAME>` | Override the `Node.js` environment                                                                                             |
| `--Dependency <NAME>`  | Override the dependency source                                                                                                 |
| `--Env KEY=VALUE`      | Override an environment variable; repeatable                                                                                   |
| `--MergeEnv`           | Merge the shell environment with the profile environment (default `true`)                                                      |
| `--DryRun`             | Print the resolved configuration and build nothing                                                                             |
| `--Verbose`            | Print every resolved value                                                                                                     |

### Value Enums

A closed value set is a `#[derive(ValueEnum)]` enum with one doc comment per
variant and an explicit `#[value(name = "...")]`. clap renders the variant doc
comments under `Possible values:`, so the help text and the parser stay one
definition.

---

## Dispatch and Errors ⚠️

- `Run::Fn` returns the crate's error type. `Main.rs` prints `Error: <cause>` to
  standard error and exits `1`.
- **Exit codes**: `0` success; `1` refusal or runtime failure; `2` usage or
  parse error (clap's own exit). `--help` and `--version` exit `0`.
- A refusal is an error: a verb that prints a problem and exits `0` is a defect,
  because a script reads the exit status.
- No panic on user input. A missing required value, an unknown path, an absent
  record and a failed gate all return an error.
- A gate verb (`--Check`, `--Verify`, `Selfcheck`) exits non-zero when the gate
  fails and prints the rows it checked.

---

## Help and Version ❓

- `about` on `Root::Struct` is one sentence naming the binary and what it owns:
  [`Maintain`][Maintain] 💪🏻 - "Land maintenance: the policy, the repositories
  and the manifests".
- Every verb has a one-line doc comment (imperative, naming the object). Every
  flag has a doc comment. Every value-enum variant has a doc comment. These
  comments are the help text; there is no second help string, no `USAGE`
  constant and no hand-written `help` command.
- `--help`/`-h` and `--version`/`-V` are clap's. `--version` prints the program
  name and `Version::Identity`.
- `--help` is the reference. A README example that the parser would refuse is a
  documentation defect.

---

## Tutorials 📖

Every binary's `README.md` carries one `### CLI 📟` section, in the same shape
and the same order as the verb enum:

- one line per verb, in `CLI::Verb::Enum` order, using the installed binary name
  or `cargo run -p <Crate> --`:
  `cargo run -p Maintain -- Repository Status --DryRun`;
- the operation is positional (`Maintain Repository Status`, not
  `--Operation Status`);
- every flag is PascalCase and every example is runnable as written;
- a short closing paragraph naming the default verb or the default value a
  reader needs.

The section describes the surface the parser accepts. The parser is the
authority; the README is updated in the same change as the parser.

---

## Tests 🧪

Every binary's checks live as Rust tests under `Test/` (one `[[test]]` entry per
suite). Each Element keeps its own build and smoke scripts (`prepublishOnly.sh`,
and `Run.sh` where present); `Element/Vine/Test/Run.sh` runs the [Vine][Vine] 🌿
gate chain. A CLI check is a parse test (`try_parse_from`) or a dispatch probe,
run by `cargo test`.

---

## Migration Checklist ✅

For each binary, in order:

- [ ] `CLI/Root.rs`, `CLI/Verb.rs`, `CLI/Run.rs`, `CLI/Version.rs` exist (or the
      grouped equivalents) and follow the tree above.
- [ ] `Main.rs` parses `CLI::Root::Struct::parse()` and dispatches
      `CLI::Run::Fn`; nothing else.
- [ ] Every verb, long flag and value-enum variant is PascalCase with an
      explicit `#[command(name)]`, `#[arg(long)]` or `#[value(name)]`; every
      long flag carries its lowercase alias.
- [ ] `Run::Fn` matches the enum exhaustively; `None` is handled.
- [ ] Help comes from doc comments; no hand-written usage string.
- [ ] Errors print `Error: <cause>` and exit `1`; clap handles exit `2`.
- [ ] `README.md` `### CLI 📟` section matches the parser verb for verb.
- [ ] Parse tests use the new spellings; a `--help` smoke test exits `0`.
- [ ] Callers are swept with `rg` and updated in the same change.

---

## Inventory 🗂️

Every binary under `Element/`, `Substrate/` and `Container/`, with the shape it
has today and the work it needs. [`Maintain`][Maintain] 💪🏻 is the reference.

| Binary                                   | Location                            | Shape today                                                                                                                                                                                                                                                                                                                                                                   | Work                                                                                                                     |
| ---------------------------------------- | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| [`Maintain`][Maintain] 💪🏻                | `Element/Maintain`                  | Reference: `CLI/Root`, `CLI/Verb` (64 PascalCase verbs), `CLI/Run` (+ `CLI/Run/Contract/Dispatch`), `CLI/Version` (+ `CLI/Version/Identity`), exhaustive dispatch; `Policy` takes no flags and prints the compiled policy; `Build` and `Run` are configuration-driven; `Script` owns `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize` and `Updater`            | Conformant; `Build --Variant`/`--Profile`, the `Script` operations and the `Format` passes cover the maintenance surface |
| [`Exchange`][Exchange] 🔁                | `Element/Exchange`                  | **Conformant**: `CLI/Root`, `CLI/Verb` (10 PascalCase verbs: `Scan`, `Project`, `Dialects`, `Atlas`, `Recurse`, `Resolve`, `Publish`, `Catalog`, `Generation`, `Summary`), `CLI/Run` (exhaustive, default `Summary`), `CLI/Version`; binary [`Exchange`][Exchange]                                                                                                            | New Element; clap                                                                                                        |
| [`Rest`][Rest] ⛱️                        | `Element/Rest`                      | **Migrated (pilot)**: `CLI/Parser/{Root,Verb,Version}`, `CLI/Parser/Verb` (14 PascalCase verbs: `Walk`, `Compile`, `Bundle`, `WorkbenchBundle`, `Watch`, `Land`, `Reach`, `Explore`, `Model`, `Fact`, `History`, `Server`, `Artifact`, `Provider`), `CLI/Run/Fn` (exhaustive, async), `CLI/Run/*` verb bodies; bare invocation runs `Walk`                                    | Conformant; `prepublishOnly.sh` and README use the parser; `Test/*.rs` is the test surface                               |
| [`Air`][Air] 🪁                          | `Element/Air`                       | **Migrated**: `CLI/Root`, `CLI/Verb` (7 PascalCase verbs: `Start`, `Status`, `Restart`, `Config`, `Metrics`, `Logs`, `Debug`; `Config` operations `Get`/`Set`/`Reload`/`Show`/`Validate`, `Debug` operations `DumpState`/`DumpConnections`/`HealthCheck`/`Diagnostics`), `CLI/Run` (`Outcome::Daemon` or `Outcome::Command`), `CLI/Version`; bare invocation maps to `Daemon` | Conformant; README and `Element/Air/Configuration/Source/CLI/Test.rs` updated                                            |
| [`Water`][Water] 💧                      | `Element/Water`                     | **Research archive (excluded from workspace)**: `CLI/Root`, `CLI/Verb` (28 PascalCase verbs), `CLI/Run` (exhaustive, `Result<(), String>`), `CLI/Version`; `Element/Water/Configuration/Source/CLI/Run/{Collect,Compare_Tree,Drain,Emit_Check,VSCode}.rs` hold the helpers; all paths and options are named flags                                                                                               | Research archive; not part of the workspace build                                                                         |
| [`Water`][Water] 💧 `Extension`          | `Element/Water/Extension`           | **Research archive (excluded from workspace)**: `CLI/Root`, `CLI/Verb` (`Build --WaterDir/--Out/--Schema/--Policy`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                                   | Conformant; clap added                                                                                                   |
| [`Water`][Water] 💧 `ExampleRecord`      | `Element/Water/Example/Record`      | **Research archive (excluded from workspace)**: `CLI/Root`, `CLI/Verb` (`Run --Root`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                                                                 | Conformant; clap added                                                                                                   |
| [`Water`][Water] 💧 `ExamplePassthrough` | `Element/Water/Example/Passthrough` | **Research archive (excluded from workspace)**: `CLI/Root`, `CLI/Verb` (`Run --Root`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                                                                 | Conformant; clap added                                                                                                   |
| [`Grove`][Grove] 🌳                      | `Element/Grove`                     | **Migrated**: `CLI/Root`, `CLI/Verb` (5 PascalCase verbs: `Standalone`, `Service`, `Validate`, `Build`, `List`; `Verb::Common` flattens `--Verbose`/`--LogFormat` onto each), `CLI/Run` (exhaustive, async), `CLI/Version`; mode bodies live outside `Main.rs`                                                                                                                | Conformant; README and `Element/Grove/Configuration/Source/CLI/Test.rs` updated                                          |
| `DescriptorMain`                         | `Element/Vine`                      | **Migrated**: `CLI/Root`, `CLI/Verb` (`Export --Out`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                                                               | Conformant; README updated; clap added                                                                                   |
| `Feature`                                | `Element/Maintain/Intake`           | **Migrated**: `CLI/Root`, `CLI/Verb` (`Known`, `Line --Mechanism`, `Manifest --Path --Mechanism`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                   | Conformant; clap added                                                                                                   |
| [`SideCar`][SideCar] 🚃                  | `Element/SideCar`                   | **Migrated**: `CLI/Root`, `CLI/Verb` (`Vendor`), `CLI/Run` (default `Vendor` -> `Download::Fn`), `CLI/Version`                                                                                                                                                                                                                                                                | Conformant; clap added                                                                                                   |
| `Download`                               | `Element/SideCar`                   | **Migrated**: own bin at `Element/SideCar/Configuration/Source/Bin/Download.rs`; `Element/SideCar/Configuration/Source/CLI/Download/{Root,Verb,Run}` (`Vendor`, default)                                                                                                                                                                                                      | Conformant; clap added                                                                                                   |
| `SideCarServe`                           | `Element/SideCar`                   | **Migrated**: `Element/SideCar/Configuration/Source/CLI/Serve/{Root,Verb,Run}` (`Serve --Tree --Node --Port`); launcher helpers in `Element/SideCar/Configuration/Source/CLI/Serve/Run.rs`                                                                                                                                                                                    | Conformant; README updated                                                                                               |
| [`Mountain`][Mountain] ⛰️                | `Element/Mountain`                  | **Migrated**: `CLI/Root`, `CLI/Verb` (`Open --Folder --Workspace`), `CLI/Run` (`Outcome::Launch`), `CLI/Version`                                                                                                                                                                                                                                                              | Conformant; README/launch path updated                                                                                   |
| `ObservationMain`                        | `Element/Mountain/Lower`            | **Migrated**: `CLI/Root`, `CLI/Verb` (`Observe --MountainRoot --Out [--EditorRoot]`), `CLI/Run`, `CLI/Version`                                                                                                                                                                                                                                                                | Conformant; clap added                                                                                                   |
| `ConsoleViewer`                          | `Container/ConsoleViewer`           | **Migrated**: `Container/ConsoleViewer/Source/CLI/Viewer/{Root,Verb,Run,Version}` (`Serve`, default)                                                                                                                                                                                                                                                                          | Conformant; clap added to its own workspace                                                                              |
| `Bundle`                                 | `Container/ConsoleViewer`           | **Migrated**: `Container/ConsoleViewer/Source/CLI/Bundle/{Root,Verb,Run,Version}` (`Write --Binary --Assets`)                                                                                                                                                                                                                                                                 | Conformant; clap added                                                                                                   |
| `store`                                  | `Substrate/Store`                   | **Migrated**: `Substrate/Store/Source/Runtime/CLI/{Root,Verb,Run,Version}`, `CLI/Verb` (47 PascalCase verbs, `--Store` + named flags), `CLI/Run` (exhaustive), `CLI/Version`                                                                                                                                                                                                  | Conformant at the CLI surface; per-verb helpers still take an argv slice (typed-signature follow-up)                     |

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
