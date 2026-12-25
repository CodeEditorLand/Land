# Land build-profile configs

This directory is the generated Cargo profile surface for Land's route profiles.

## Authored source

`profiles.toml` is the source of truth for route→compiler-profile pairings. It
names all 48 reachable route profiles (the 39 literal [Mountain][Mountain] ⛰️ table entries
plus the nine configured extras) and selects `dev` or `release` for each. The
environment for a route profile is not duplicated here: `Maintain Template`
resolves it from the route table, `.vscode/land-config.json`, and the
`.env.Land*` files, then writes it into the generated config.

## Generated output

`Maintain Codegen Profiles` writes:

- `generated/profiles/<route>.toml` — one self-contained Cargo config per route
  profile. It contains `[build] profile = "<compiler>"` and the resolved `[env]`
  values.
- `generated/pairings.toml` — the resolved route→compiler→config→alias manifest.
- `generated/aliases.toml` — the `[alias]` table exported into the root
  `.cargo/config.toml` through its optional `include`.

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
resolved environment travel together. The build alias also passes the route's
real Cargo features (`Route*`, plus `DevLog` for debug profiles). The alias
builds [`Mountain`][Mountain] ⛰️; Tauri packaging and the non-Rust stages remain in
`Maintain Build`.

## Checking without building

The generated config also works for `cargo check`, and each route has a check
alias that carries the same features:

```sh
cargo land-check-debug-electron
cargo land-check-debug-mountain
```

`cargo check` runs [Mountain][Mountain] ⛰️'s build script and therefore sees the same profile
environment and Cargo features. It does not package the application. For a
direct invocation, pass the features listed in `generated/pairings.toml`:

```sh
cargo --config .config/land/generated/profiles/debug-mountain.toml check \
  -p Mountain --features RouteWindow,RouteIPC,RouteCocoon,DevLog
```

Route gates are real Cargo features for generated aliases and `Maintain Build`;
the build script keeps a fallback for an unconfigured direct `cargo build` or
`cargo check`.

## What still needs [Maintain][Maintain] 💪🏻

The generated aliases do not invoke `Maintain.exe`; a clean checkout can run
`cargo land-debug-electron` without a prebuilt [Maintain][Maintain] 💪🏻 binary. Cargo still
compiles the [`Maintain`][Maintain] 💪🏻 **library** because [`Mountain`][Mountain] ⛰️ depends on it and its
build script calls the Maintain-owned [Mountain][Mountain] ⛰️ build transaction.

The full application pipeline is still `Maintain Build` ([Wind][Wind] 🍃, [Rest][Rest] ⛱️, [Cocoon][Cocoon] 🦋,
[Sky][Sky] 🌌, sidecar staging and Tauri packaging). `cargo build` alone builds Rust
targets, not that pipeline.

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
