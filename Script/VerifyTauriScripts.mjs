#!/usr/bin/env node
/**
 * Deterministic, dependency-free checks for the vendored Tauri runtime scripts.
 *
 * Run from anywhere: `node Script/VerifyTauriScripts.mjs`
 *
 * Checks:
 * - every script embedded by the tauri crate has `rerun-if-changed` tracking
 *   in `crates/tauri/build.rs` (and tauri-utils' isolation script likewise);
 * - the raw scripts and the template-substituted `ipc-protocol.js` parse;
 * - `ipc-protocol.js` behaves correctly for healthy, unloading, failing and
 *   HTTPS transport cases using a simulated window/fetch environment.
 *
 * Writes nothing and needs no cargo/WebView. Exit code 1 on any failure.
 */
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), '..')
const TauriRoot = join(RepoRoot, 'Dependency/Tauri/Dependency/Tauri')
const TauriCrate = join(TauriRoot, 'crates/tauri')
const ScriptsDir = join(TauriCrate, 'scripts')

const Passed = []
const Failed = []
const Check = (Name, Condition, Detail = '') => {
  if (Condition) Passed.push(Name)
  else Failed.push(`${Name}${Detail ? ` :: ${Detail}` : ''}`)
}

const Compile = (Name, Source) => {
  try {
    new vm.Script(Source, { filename: Name })
    Check(`parses: ${Name}`, true)
    return true
  } catch (Error) {
    Check(`parses: ${Name}`, false, Error && Error.stack ? Error.stack : String(Error))
    return false
  }
}

const Walk = (Directory) => {
  const Found = []
  for (const Entry of readdirSync(Directory)) {
    const Full = join(Directory, Entry)
    if (statSync(Full).isDirectory()) Found.push(...Walk(Full))
    else if (Full.endsWith('.js')) Found.push(Full)
  }
  return Found
}

// ---- 1. Build tracking for every embedded script -------------------------

const BuildRs = readFileSync(join(TauriCrate, 'build.rs'), 'utf8')
const Embedded = [
  ...Walk(ScriptsDir).map(
    (File) => `scripts/${relative(ScriptsDir, File).split(sep).join('/')}`,
  ),
  ...Walk(join(TauriCrate, 'src'))
    .map((File) => relative(TauriCrate, File).split(sep).join('/'))
    .filter((File) => File.startsWith('src/')),
]
for (const RelativePath of Embedded) {
  Check(
    `build.rs tracks ${RelativePath}`,
    BuildRs.includes(`"${RelativePath}"`),
  )
}
Check(
  'build.rs tracks the permissions directory',
  BuildRs.includes('"permissions"'),
)

const UtilsBuildRs = readFileSync(
  join(TauriRoot, 'crates/tauri-utils/build.rs'),
  'utf8',
)
Check(
  'tauri-utils/build.rs tracks src/pattern/isolation.js',
  UtilsBuildRs.includes('rerun-if-changed=src/pattern/isolation.js'),
)

// ---- 2. Template substitution and syntax ---------------------------------

const ProcessFn = readFileSync(
  join(ScriptsDir, 'process-ipc-message-fn.js'),
  'utf8',
)
const IpcTemplate = readFileSync(join(ScriptsDir, 'ipc-protocol.js'), 'utf8')
const Placeholders = [
  '__RAW_process_ipc_message_fn__',
  '__TEMPLATE_invoke_key__',
  '__TEMPLATE_os_name__',
  '__TEMPLATE_fetch_channel_data_command__',
]
for (const Token of Placeholders) {
  Check(
    `ipc-protocol.js placeholder ${Token} appears once`,
    IpcTemplate.split(Token).length === 2,
  )
}
const IpcSource = IpcTemplate.replace(
  '__RAW_process_ipc_message_fn__',
  () => ProcessFn,
)
  .replace('__TEMPLATE_invoke_key__', () => JSON.stringify('invoke-key'))
  .replace('__TEMPLATE_os_name__', () => JSON.stringify('windows'))
  .replace(
    '__TEMPLATE_fetch_channel_data_command__',
    () => JSON.stringify('plugin:__TAURI_CHANNEL__|fetch'),
  )
Check(
  'no unresolved template tokens after substitution',
  !/__(?:RAW|TEMPLATE)_[A-Za-z0-9_]+__/.test(IpcSource),
)

Compile('ipc-protocol.js (substituted)', IpcSource)
Compile('core.js', readFileSync(join(ScriptsDir, 'core.js'), 'utf8'))
Compile(
  'bundle.global.js',
  readFileSync(join(ScriptsDir, 'bundle.global.js'), 'utf8'),
)

// ---- 3. IPC transport lifecycle behaviour --------------------------------

const Tick = () => new Promise((Resolve) => setImmediate(Resolve))

const MakeEnv = (Options = {}) => {
  const Listeners = {}
  const Events = []
  const Warnings = []
  const State = { FetchCalls: 0 }
  const Env = {
    console: {
      warn: (...Args) => Warnings.push(Args),
      debug() {},
      error: (...Args) => Events.push(['error', ...Args]),
    },
    Headers,
    setTimeout,
    location: { protocol: Options.protocol ?? 'http:' },
    fetch: Options.fetch
      ? (...Args) => {
          State.FetchCalls++
          return Options.fetch(...Args)
        }
      : () => {
          throw new Error('fetch not stubbed')
        },
  }
  Env.window = {
    location: Env.location,
    __TAURI_INTERNALS__: {
      convertFileSrc: (Cmd, Protocol) =>
        `http://${Protocol}.localhost/${encodeURIComponent(Cmd)}`,
      runCallback: (Id, Data) => Events.push(['callback', Id, Data]),
    },
    ipc: { postMessage: (Data) => Events.push(['postMessage', JSON.parse(Data)]) },
    addEventListener: (Name, Fn) => {
      ;(Listeners[Name] ||= []).push(Fn)
    },
  }
  Env.window.window = Env.window
  Env.window.Headers = Headers
  Env.window.console = Env.console
  Env.window.fetch = Env.fetch
  Env.window.setTimeout = setTimeout
  const Dispatch = (Name, Event) => {
    for (const Fn of Listeners[Name] || []) Fn(Event || {})
  }
  const Run = () => vm.runInNewContext(IpcSource, Env.window)
  const Send = (Cmd = 'test', Payload = { a: 1 }) =>
    Env.window.__TAURI_INTERNALS__.postMessage({
      cmd: Cmd,
      callback: 11,
      error: 22,
      payload: Payload,
      options: undefined,
    })
  return { Env, State, Events, Warnings, Dispatch, Run, Send }
}

const Deferred = () => {
  let Resolve
  let Reject
  const PromiseValue = new Promise((Res, Rej) => {
    Resolve = Res
    Reject = Rej
  })
  return { Promise: PromiseValue, Resolve, Reject }
}

const RunHarness = async () => {
  // A: healthy custom protocol resolves the callback.
  {
    const E = MakeEnv({
      fetch: async () => ({
        headers: new Headers({
          'Tauri-Response': 'ok',
          'content-type': 'application/json',
        }),
        json: async () => ({ ok: true }),
      }),
    })
    E.Run()
    E.Send()
    await Tick()
    await Tick()
    Check(
      'A healthy fetch resolves callback',
      E.Events.some((X) => X[0] === 'callback' && X[1] === 11 && X[2].ok === true) &&
        E.Warnings.length === 0 &&
        !E.Events.some((X) => X[0] === 'postMessage'),
    )
  }

  // B: in-flight fetch rejected after pagehide -> silent, no replay, no callback.
  {
    const D = Deferred()
    const E = MakeEnv({ fetch: () => D.Promise })
    E.Run()
    E.Send('plugin:__TAURI_CHANNEL__|fetch')
    E.Dispatch('pagehide', { persisted: false })
    D.Reject(new TypeError('Failed to fetch'))
    await Tick()
    await Tick()
    Check(
      'B teardown abort is silent and not replayed',
      E.Warnings.length === 0 &&
        !E.Events.some((X) => X[0] === 'postMessage') &&
        !E.Events.some((X) => X[0] === 'callback'),
      `warnings=${E.Warnings.length} events=${JSON.stringify(E.Events)}`,
    )
  }

  // C: genuine live failure warns once, falls back once, later calls skip fetch.
  {
    let Calls = 0
    const E = MakeEnv({
      fetch: () => {
        Calls++
        return Promise.reject(new TypeError('Failed to fetch'))
      },
    })
    E.Run()
    E.Send('first')
    await Tick()
    await Tick()
    E.Send('second')
    await Tick()
    const Posted = E.Events.filter((X) => X[0] === 'postMessage').map((X) => X[1])
    Check(
      'C genuine failure warns once',
      E.Warnings.length === 1 &&
        String(E.Warnings[0][0]).startsWith('IPC custom protocol failed'),
      `warnings=${E.Warnings.length}`,
    )
    Check(
      'C fallback replays first call and switches transport',
      Calls === 1 &&
        Posted.length === 2 &&
        Posted[0].cmd === 'first' &&
        Posted[0].options.customProtocolIpcBlocked === true &&
        Posted[1].cmd === 'second' &&
        Posted[1].options.customProtocolIpcBlocked === true,
      JSON.stringify({ Calls, Posted }),
    )
  }

  // D: HTTPS page skips custom protocol entirely, including channel-data fetch.
  {
    let Calls = 0
    const E = MakeEnv({
      protocol: 'https:',
      fetch: () => {
        Calls++
        return Promise.reject(new TypeError('should not fetch'))
      },
    })
    E.Run()
    E.Send('https-cmd')
    E.Send('plugin:__TAURI_CHANNEL__|fetch')
    await Tick()
    const Posted = E.Events.filter((X) => X[0] === 'postMessage').map((X) => X[1])
    Check(
      'D https uses postMessage directly for all commands',
      Calls === 0 &&
        E.Warnings.length === 0 &&
        Posted.length === 2 &&
        Posted.every((X) => X.options.customProtocolIpcBlocked === false),
      `calls=${Calls} posted=${Posted.length}`,
    )
  }

  // E: second injection is a no-op, does not throw or replace the transport.
  {
    const E = MakeEnv({ protocol: 'https:' })
    E.Run()
    const First = E.Env.window.__TAURI_INTERNALS__.postMessage
    let Threw = null
    try {
      E.Run()
    } catch (Error) {
      Threw = Error
    }
    E.Send('once')
    const Posted = E.Events.filter((X) => X[0] === 'postMessage')
    Check(
      'E duplicate injection is idempotent',
      Threw === null &&
        E.Env.window.__TAURI_INTERNALS__.postMessage === First &&
        Posted.length === 1,
      `threw=${Threw}`,
    )
  }

  // F: Land force flag routes cleanup through postMessage.
  {
    let Calls = 0
    const E = MakeEnv({
      fetch: () => {
        Calls++
        return Promise.reject(new TypeError('should not fetch'))
      },
    })
    E.Run()
    E.Env.window.__LAND_FORCE_POSTMESSAGE_IPC__ = true
    E.Send('unlisten')
    await Tick()
    const Posted = E.Events.filter((X) => X[0] === 'postMessage')
    Check(
      'F Land force flag uses postMessage',
      Calls === 0 &&
        E.Warnings.length === 0 &&
        Posted.length === 1 &&
        Posted[0][1].cmd === 'unlisten',
    )
  }

  // G: response resolving after pagehide is dropped silently.
  {
    const D = Deferred()
    const E = MakeEnv({ fetch: () => D.Promise })
    E.Run()
    E.Send('late')
    E.Dispatch('pagehide', { persisted: false })
    D.Resolve({
      headers: new Headers({
        'Tauri-Response': 'ok',
        'content-type': 'application/json',
      }),
      json: async () => ({ late: true }),
    })
    await Tick()
    await Tick()
    Check(
      'G response after pagehide is ignored',
      E.Warnings.length === 0 &&
        !E.Events.some((X) => X[0] === 'callback') &&
        !E.Events.some((X) => X[0] === 'postMessage'),
    )
  }

  // H: bfcache restore re-enables custom protocol.
  {
    let Calls = 0
    const E = MakeEnv({
      fetch: async () => {
        Calls++
        return {
          headers: new Headers({
            'Tauri-Response': 'ok',
            'content-type': 'application/json',
          }),
          json: async () => ({ restored: true }),
        }
      },
    })
    E.Run()
    E.Dispatch('pagehide', { persisted: true })
    E.Dispatch('pageshow', { persisted: true })
    E.Send('after-restore')
    await Tick()
    await Tick()
    Check(
      'H pageshow persisted resets lifecycle',
      Calls === 1 &&
        E.Events.some((X) => X[0] === 'callback' && X[2].restored === true) &&
        E.Warnings.length === 0,
    )
  }
}

await RunHarness()

for (const Name of Passed) console.log(`PASS ${Name}`)
for (const Name of Failed) console.log(`FAIL ${Name}`)
console.log(`\n${Passed.length} passed, ${Failed.length} failed`)
if (Failed.length > 0) process.exitCode = 1
