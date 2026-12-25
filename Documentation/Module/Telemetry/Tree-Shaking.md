# Production Zero: Tree-Shaking Telemetry

The contract: a `cargo build --release` of any `Rust` Element and an
`astro build` of [`Sky`][Sky] 🌌 must contain zero telemetry SDK bytes, no `OTLP`
collector URL, and no `land:` event prefix. Telemetry is `OTLP`-only and dev
opt-in.

> [!IMPORTANT]
>
> The compile-time gates are the primary guarantee;
> `.env.Land.Production.Telemetry` (`Capture=false`, `Emit=false`) is the
> runtime belt-and-braces switch.

---

## Table of Contents 📑

1. [The Three Gates](#the-three-gates)
2. [Rust Gate](#rust-gate)
3. [TypeScript Gate](#typescript-gate)
4. [Astro Gate](#astro-gate)
5. [Worker Gate](#worker-gate)
6. [Release Overlay](#release-overlay)
7. [Smoke Test](#smoke-test)
8. [Related Documentation](#related-documentation)

---

## The Three Gates 🗺️

Every capture site is gated by three layers stacked from outside in.

| Gate                           | Phase        | Effect                                                          |
| ------------------------------ | ------------ | --------------------------------------------------------------- |
| Build mode gate                | Compile-time | Drops the whole stack from release and production bundles       |
| Master kill switch (`Capture`) | Runtime      | Drops the runtime call regardless of build mode; airgapped runs |
| Pipe toggle (`Emit`)           | Runtime      | Lets the `OTLP` pipe be flipped independently                   |

Production builds rely on the build mode gate, so the two runtime gates never
run.

```mermaid
graph TB
    S[Capture site] --> G1[Build mode gate]
    G1 -->|release or production| Z[Stack removed]
    G1 -->|debug| G2[Capture kill switch]
    G2 -->|Capture false| Z
    G2 -->|Capture true| G3[Per-pipe toggles]
    G3 --> E[Emit]
```

---

## Rust Gate 📦

`cfg!(debug_assertions)` is `false` in `--release`.

`Element/Common/Configuration/Source/Communication/Telemetry/Allowed/OTLP.rs`:

```rust
pub fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	let C = Cached::Fn();

	C.Capture && C.Emit
}
```

`Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Span.rs`
returns early when `Allowed::OTLP::Fn()` is false, before it delegates to
`Console::Telemetry::Emit::Traces::Span_Gated::Fn`.

`Element/Mountain/Configuration/Source/Diagnostics/Emit/EmissionAllowed.rs`
repeats the build-constant rule for the [`Mountain`][Mountain] ⛰️ macros:

```rust
pub(super) fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return false;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return false;
	}

	true
}
```

The `otel_span!` and `otel_event!` bodies are behind
`#[cfg(feature = "Telemetry")]`
(`Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelSpan.rs` and
`OTelEvent.rs`). `Telemetry` is declared in `Element/Mountain/Cargo.toml` and is
not in `default`, so a plain release build compiles both macros to nothing.

The `DevLog` feature is emitted only for the `debug` Cargo profile by
`Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Pipeline/Run.rs`;
`Element/Mountain/Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` is compiled
under `any(feature = "DevLog", feature = "Telemetry")`, so a release build has
no IPC span module either.

Verify after a release build:

```sh
cargo run -p Maintain -- Test --Telemetry --Target mountain
```

---

## TypeScript Gate 📦

The build toolchain substitutes `process.env.NODE_ENV` and `import.meta.env.DEV`
literally at build time.

`Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts` starts with
a production early return, so the span payload construction below it is dead
code in a production bundle:

```ts
if (process.env["NODE_ENV"] === "production") return;

if (!State.OTLPAvailable) return;
```

`Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts`
folds the same check into `Emit`:

```ts
export default (): Configuration => ({
	Emit:
		ReadBoolean("Emit", true) &&
		ReadBoolean("Capture", true) &&
		process.env["NODE_ENV"] !== "production",
	Pipe: ReadString("Pipe", "http://127.0.0.1:4318"),
});
```

`Element/Cocoon/Source/Hooks/Telemetry/Function/Active.ts` gates optional hook
spans on `Configuration().Emit`, so the hook path is silent when the production
define closes it.

The shared scan has no `cocoon` target; the `NODE_ENV` define and the early
return are the [Cocoon][Cocoon] 🦋 production mechanism, and `Test --Telemetry` covers
`mountain`, `sky` and `worker`.

---

## Astro Gate 📦

`Vite` replaces `import.meta.env.DEV` with `false` for `astro build`. Wrap every
[`Sky`][Sky] 🌌 bridge import in the following guard
(`Element/Sky/Source/Workbench/TelemetryBridge.astro`):

```astro
<script type="module">
	if (import.meta.env.DEV) {
		// OTLP Bridge - PerformanceObserver for land:* marks → OTLP/HTTP
		await import("../Workbench/Electron/OTELBridge.js");
	}
</script>
```

`Element/Sky/Source/Workbench/Electron/OTELBridge.ts` repeats the guard and
checks the build-baked `Capture` and `Emit` values before it arms the observer:

```ts
if (import.meta.env.DEV && OTLPPipeEnabled) {
	Observer.observe({ buffered: true, type: "mark" });

	Observer.observe({ buffered: true, type: "measure" });
}
```

The build defines come from
`Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs` through
`ResolveDefines` in `Element/Sky/astro.config.ts`.

Verify after a [`Sky`][Sky] 🌌 build:

```sh
cargo run -p Maintain -- Test --Telemetry --Target sky
```

---

## Worker Gate 📦

`Element/Worker/Source/Worker.ts` lazy-imports the bridge only in development:

```ts
let WorkerTelemetry: typeof import("./Telemetry/Bridge.js") | undefined;

if (__DEV__) {
	void import("./Telemetry/Bridge.js")
		.then((Module) => {
			WorkerTelemetry = Module;

			Module.Initialize();
		})
		.catch(() => {});
}
```

`__DEV__` is defined from `NODE_ENV` with a `production` default in
`Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`. A
production build replaces `__DEV__` with `false`, so the import is never emitted
and the bridge never enters the module graph.

`Element/Worker/Source/Telemetry/Bridge/CaptureSpan.ts` and `CaptureEvent.ts`
also return early when `!__DEV__`, when `Emit` is false, or when `Pipe` is
empty.

Verify after a [`Worker`][Worker] 🍩 build:

```sh
cargo run -p Maintain -- Test --Telemetry --Target worker
```

---

## Release Overlay 🔑

`.env.Land.Production.Telemetry` exists in the tree with the following values.

| Var       | Value                   |
| --------- | ----------------------- |
| `Pipe`    | `http://127.0.0.1:4318` |
| `Emit`    | `false`                 |
| `Capture` | `false`                 |
| `Trace`   | _(empty)_               |
| `Record`  | `0`                     |

It is merged after `.env.Land.Telemetry` when `Release` is true, as implemented
by `Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs` and the
domain order in `Substrate/Compositional/Source/Environment/Root/Domains.rs`.
The compile-time gates above are the primary guarantee; `Capture=false` and
`Emit=false` short-circuit any path the tree-shake might miss.

There is no third-party capture key and no external analytics SDK in the release
path.

---

## Smoke Test 📋

Run the tree-shake check over built artifacts with the following command.

```sh
cargo run -p Maintain -- Test --Telemetry
```

`Element/Maintain/Configuration/Source/Test/Telemetry.rs` scans built binaries
and JavaScript bundles for forbidden telemetry names.

- `mountain` scans the release binaries listed in
  `Element/Maintain/Configuration/Source/Test/Telemetry/Config/Binaries.rs`:
  `Element/Mountain/Target/release/Mountain`, `Element/Air/Target/release/Air`,
  `Element/Rest/Target/release/Rest`, `Element/Grove/Target/release/Grove`,
  `Element/SideCar/Target/release/SideCar` and
  `Element/SideCar/Target/release/Download`.
- `sky` scans `.js` files under `Element/Sky/Target/Static`.
- `worker` scans `.js` files under `Element/Worker/Target`.
- `cocoon` is in the default target list but is not handled; the scan prints a
  warning and skips it.
- A missing artifact is reported as `skip` and does not fail the check.
- The scan prunes `node_modules` and `Documentation` directories and skips
  `.map` files.
- The forbidden patterns live in
  `Element/Maintain/Configuration/Source/Test/Telemetry/Config/Patterns.rs`;
  they include `/v1/traces` and `land:`, plus third-party capture markers.
- A surviving forbidden name fails the check; `--DryRun` prints the plan and
  reports no hits.

`--Target` narrows the scan to one consumer (`mountain`, `sky` or `worker`).
`--Check` on the `Test` verb is for `cargo check`, not the telemetry scan.

---

## Related Documentation 📖

- [Overview](Overview.md) - the `OTLP` telemetry design.
- [OpenTelemetry Integration Pattern](Effect-OTel.md) - the current `OTLP` span
  and export integration pattern.
- [Sidecars](Sidecars.md) - per-tier `Rust` sidecar wiring.
- [Building](../../GitHub/Building.md) - build profiles and artifact layout.
- [Build Pipeline](../../GitHub/BuildPipeline.md) - build-phase ordering.
- [Environment Variables](../../GitHub/EnvironmentVariables.md) - environment
  reference.
- [Build Matrix](../../GitHub/BuildMatrix.md) - profile matrix.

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
