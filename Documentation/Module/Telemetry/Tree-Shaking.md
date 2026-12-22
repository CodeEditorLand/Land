# Production Zero: Tree-Shaking Telemetry

> [!IMPORTANT]
> **Current state:** telemetry is `OTLP`-only and dev opt-in. `PostHog` is
> decommissioned and the `Output` Element no longer exists (`Rest` owns the
> compiled tree); `PostHog`, `posthog-js` and `Output` references below are
> historical. The production guarantee is: no telemetry SDK bytes, no `OTLP`
> collector URL, and no PostHog endpoint or `posthog-js` import.

The contract: a `cargo build --release` of any `Rust` Element and an `astro
build` of `Sky` must contain the following.

- Zero bytes of telemetry SDK code.
- No `PostHog` endpoint string.
- No `OTLP` collector URL.
- No `posthog-js` import.

---

## Table of Contents 📖

1. [The Three Gates](#the-three-gates)
2. [Rust Gate](#rust-gate)
3. [TypeScript Gate](#typescript-gate)
4. [Astro Gate](#astro-gate)
5. [The phc Key](#the-phc-key)
6. [Smoke Test](#smoke-test)
7. [Related Documentation](#related-documentation)

---

## The Three Gates 🗺️

Every capture site is gated by three layers stacked from outside in.

| Gate                               | Phase             | Effect                                                          |
| ---------------------------------- | ----------------- | --------------------------------------------------------------- |
| Build mode gate                    | Compile-time      | Drops the whole stack from release and production bundles       |
| Master kill switch (`Capture`)     | Runtime           | Drops the runtime call regardless of build mode; airgapped runs |
| Pipe toggle (`Emit`)               | Runtime           | Lets the `OTLP` pipe be flipped independently                   |

Production builds rely on the build mode gate, so the two runtime gates never
run.

The pipe toggle was originally named `OTLPEnabled`; the current name is `Emit`.
The old `.env.Land.PostHog*` files and `Report` key are historical.

```mermaid
graph TB
    S[Capture site] --> G1[Build mode gate]
    G1 -->|release or production| Z[Stack removed]
    G1 -->|debug| G2[Capture kill switch]
    G2 -->|Capture false| Z
    G2 -->|Capture true| G3[Per-pipe toggles]
    G3 --> R[Report]
    G3 --> E[Emit]
```

---

## Rust Gate 📦

`cfg!(debug_assertions)` is `false` in `--release`.

```rust
pub fn Fn(EventName: &str, Properties: Option<Vec<(&str, &str)>>) {
    if !cfg!(debug_assertions) { return; }
    if std::env::var("Capture").as_deref() == Ok("false") { return; }
    /* ...call PostHog... */
}
```

The compiler and linker then do the following.

- LLVM constant-folds the `if` and drops the dead branch.
- The `posthog-rs` calls underneath become unreachable.
- Linker GC strips the symbol entirely.

Verify with the following commands.

```sh
cargo build -p Mountain --release
strings Element/Mountain/Target/release/Mountain | grep -c "posthog\|/capture/\|i.posthog.com"
# 0
```

---

## TypeScript Gate 📦

`esbuild` and `Vite` substitute `process.env.NODE_ENV` and `import.meta.env.DEV`
literally at build time when configured with `define`.

```ts
// esbuild.config.ts
{
    define: {
        "process.env.NODE_ENV": JSON.stringify(
            process.env["NODE_ENV"] ?? "development",
        ),
    },
}
```

The bridge uses a lazy import so the SDK stays out of the module graph.

```ts
let Bridge: typeof import("./PostHogBridge.js") | undefined;
if (process.env.NODE_ENV !== "production") {
	Bridge = await import("./PostHogBridge.js");
}
export const CaptureEvent = (
	Name: string,
	Properties: Record<string, unknown>,
): void => {
	Bridge?.CaptureEvent(Name, Properties);
};
```

In a production build `esbuild` rewrites the guard as follows.

```js
if ("production" !== "production") {
	Bridge = await import("./PostHogBridge.js");
}
```

The rewrite has three consequences.

- It constant-folds to `if (false)`.
- It drops the `await import()`.
- The chunk graph never sees `PostHogBridge.js`.

Verify with the following commands.

```sh
NODE_ENV=production pnpm run --filter Cocoon build
grep -rn "i.posthog.com\|/batch/" Element/Cocoon/Target/
# 0 matches
```

---

## Astro Gate 📦

`Vite` replaces `import.meta.env.DEV` with `false` for `astro build`. Wrap every
`Sky` bridge import in the following guard.

```ts
if (import.meta.env.DEV) {
	const { default: InitTelemetry } = await import("./Telemetry/Bridge.js");
	InitTelemetry();
}
```

Verify with the following commands.

```sh
pnpm run --filter Sky build
grep -rn "posthog\|otlp\|jaeger" Element/Sky/Target/Static/Application/
# 0 matches
```

---

## The phc Key 🔑

The `phc_` key has a narrow release path.

- It is built into release builds only if a release path imports the bridge.
- The build mode gate means a clean release never sees the key.
- The few release-mode events kept on purpose, for example license activations,
  use a separate anonymous-only key.
- That key belongs in `.env.Land.PostHog.Production`, a file not present in the
  current tree, and is gated through a different module that does not import the
  dev bridge.

---

## Smoke Test 📋

Run the tree-shake smoke test with the following command.

```sh
sh Maintain/Test/TelemetryTreeShake.sh
```

The script does the following.

- Builds `Mountain` in `--release`.
- Builds `Cocoon`, `Sky`, and `Output` with `NODE_ENV=production`.
- Runs `strings`, `grep`, and `du -sh` against the output.
- Fails CI if any forbidden symbol is found.

`Maintain/Test/TelemetryTreeShake.sh` lands in the same commit as the `Wind` and
`Sky` bridges.

---

## Related Documentation 📖

- [Overview](Overview.md) - the two-pipe telemetry design.
- [Effect-OTel](Effect-OTel.md) - the `Effect` span integration pattern.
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
