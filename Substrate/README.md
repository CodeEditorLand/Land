# Substrate

The shared substrate library: domain-neutral crates every Element may depend on
through its own `Cargo.toml`. `Kernel` is the common bottom library; substrate
crates (Connective, Lexical, Tabular, Reactive, Operational, Composite,
Compositional, Constructive, Evidential, Behavioural, Analytic, Hosted,
Normative, Projective, Syntactic, Communicative, Interactive) are extracted
here as they are proven.

Rules:

- No Element, Store, product or author names; no I/O, redb, Tauri, syn/OXC or
  proc-macro tokens in a substrate library.
- An Element depends on `Substrate/*` and on facts in the store, never on
  another Element.
- A substrate is extracted on its second consumer, with a behavioural or
  byte-identical gate.
