# Land build-profile configs

This directory is the generated Cargo profile surface for Land's route profiles.

## Authored source

`profiles.toml` is the source of truth for route→compiler-profile pairings. It
names all 48 reachable route profiles (the 39 literal [`Mountain`][Mountain] ⛰️
table entries plus the nine configured extras) and selects `dev` or `release`
for each. The environment for a route profile is not duplicated here:
`Maintain Template` resolves it from the route table,
`.vscode/land-config.json`, and the `.env.Land*` files, then writes it into the
generated config.

Each authored route pairing generates two separate builds: the unchanged base
profile and a `-reactor` variation. The generator gives the variation its own
config, aliases and pairing, prepends `ReactorBackend` to its feature list and
publishes `CargoFeatures=ReactorBackend,...` plus `IconVariant=reactor` in its
resolved environment. A Rest-kind (`Browser`/`Node` shell) variation also
appends `RestReactorBuild` after the route gates and before `DevLog`; base
profiles stay non-Reactor with their original icons.

## Generated output

`Maintain Codegen Profiles` writes:

- `generated/profiles/<route>.toml` - the base build for each of the 48 route
  profiles: `[build] profile = "<compiler>"` plus the resolved `[env]`, with no
  Reactor feature or icon override.
- `generated/profiles/<route>-reactor.toml` - the separate Reactor variation:
  the same route and compiler profile, with `CargoFeatures` starting at
  `ReactorBackend` and `IconVariant = "reactor"` in `[env]`.
- `generated/pairings.toml` - both resolved build sets (96 pairings) and their
  feature lists.
- `generated/aliases.toml` - the `[alias]` table for both sets, exported into
  the root `.cargo/config.toml` through its optional `include`.

The generated files are checked in so a clean checkout has the aliases. Run:

```sh
cargo run -p Maintain -- Codegen Profiles
```

Use `--Check` to verify that the generated files are current:

```sh
cargo run -p Maintain -- Codegen Profiles --Check
```

`Maintain Template --Check` also includes the same projection in its check,
after its earlier template checks pass.

Regenerate whenever `.env.Land*`, the route table, or `.vscode/land-config.json`
changes. The generated `[env]` is a snapshot of the resolved profile, so stale
files would keep passing old values to the build scripts.

## Building a route profile

From the Land root:

```sh
cargo land-debug-electron
cargo land-production-server
```

Each alias selects the generated config, so the compiler profile and the
resolved environment travel together. A base build alias passes the route's real
Cargo features (`Route*`, plus `DevLog` for debug profiles). The `-reactor`
alias passes `ReactorBackend` first followed by those same route features. The
alias builds [`Mountain`][Mountain] ⛰️ for Tauri and Electron shells; a
Rest-kind (`Browser`/`Node` shell) alias targets [`Rest`][Rest] ⛱️ instead,
passing only the Rest-declared features (`RestReactorBuild` for a Reactor
variation). Tauri packaging and the non-Rust stages remain in `Maintain Build`.

To build the Reactor variation, append `-reactor`:

```sh
cargo land-debug-electron-reactor
cargo land-check-debug-electron-reactor
Maintain Build --Profile debug-electron-reactor
```

### Reactor variations on Rest-kind routes

`ReactorBackend` is a Mountain feature and is forwarded to `pnpm tauri build`
for Tauri and Electron routes. The Rest-kind routes (`web-browser`,
`*-grove-web`, `*-headless`, `*-server-node`, `*-browser-bundled`) are built by
the `Rest` binary instead, and Rest's own compile-time gate is the opt-in
`RestReactorBuild` feature, not `ReactorBackend`.

The shared feature composer appends `RestReactorBuild` to every Rest-kind
`-reactor` profile, so the generated descriptor, profile environment, pairings
entry and alias all carry it. Rest-kind aliases target `-p Rest` with only the
features Rest declares: a base Rest alias runs `cargo ... build -p Rest` and a
`-reactor` alias runs `cargo ... build -p Rest --features RestReactorBuild`.
`Maintain Build` resolves the same Rest-only feature list and rebuilds
`Rest.exe` with it before running `Rest server`, so switching between base and
Reactor Rest-kind profiles toggles the Rest crate's feature set (an incremental
Rust rebuild of Rest, with dependencies cached). The shared `CargoFeatures` list
keeps the Mountain-side gates (`ReactorBackend`, route gates, `DevLog`) for
descriptor/gate parity; they are never passed to the Rest compiler.

## Checking without building

The generated config also works for `cargo check`, and each route has a check
alias that carries the same features:

```sh
cargo land-check-debug-electron
cargo land-check-debug-mountain
```

`cargo check` runs [`Mountain`][Mountain] ⛰️'s build script and therefore sees
the same profile environment and Cargo features. It does not package the
application. For a direct invocation, pass the features listed in
`generated/pairings.toml`:

```sh
cargo --config .config/land/generated/profiles/debug-mountain.toml check \
  -p Mountain --features RouteWindow,RouteIPC,RouteCocoon,DevLog
```

Route gates are real Cargo features for generated aliases and `Maintain Build`;
the build script keeps a route-only fallback for an unconfigured direct
`cargo build` or `cargo check`. Use a generated `-reactor` profile/alias or pass
`--features ReactorBackend` explicitly for Reactor builds.

## What still needs [`Maintain`][Maintain] 💪🏻

The generated aliases do not invoke `Maintain.exe`; a clean checkout can run
`cargo land-debug-electron` without a prebuilt [`Maintain`][Maintain] 💪🏻 binary.
Cargo still compiles the [`Maintain`][Maintain] 💪🏻 **library** because
[`Mountain`][Mountain] ⛰️ depends on it and its build script calls the
Maintain-owned [`Mountain`][Mountain] ⛰️ build transaction.

The full application pipeline is still `Maintain Build` ([`Wind`][Wind] 🍃,
[`Rest`][Rest] ⛱️, [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌, sidecar staging and
Tauri packaging). `cargo build` alone builds Rust targets, not that pipeline.

## Two things to know

- **Do not add `--profile` to an alias invocation.** The alias already selects
  the compiler profile. An extra `--profile` overrides only the compiler
  settings while keeping the generated environment, so the two can diverge.
- **Shell variables win over `[env]`.** Cargo `[env]` does not override an
  already-exported variable unless `force = true`. That preserves one-off
  overrides such as `TierStorage=Node cargo land-debug-electron`, but a stale
  shell variable can silently win over the generated profile. The generator
  deliberately does not force values.

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
