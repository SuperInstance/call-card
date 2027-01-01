# call-card

`call-card` matches documented calls to source. `agents-lint` checks docs presence. This crate checks that a documented call exists in source.

A documented call absent from source refuses. A present call admits.

This is an independent crate. The library has no dependencies.

## Install

The library name is `call_card`.

```rust
use call_card::check_calls;

let docs = "## Call\n\n- `assemble(fragments)`\n\n## Success\n";
let source = "pub fn assemble(fragments: &[u8]) {}";
assert!(check_calls(docs, source).unwrap().admitted);
```

## Level 1 — docs presence is not a source match

A crate can pass a docs-presence lint and still document a call that source lacks.

## Level 2 — read the Call section

Documented calls come from `docs/agents.md` heading `Call`. The README is not a substitute.

## Level 3 — refuse an absent call

A documented call absent from source refuses. A present call admits.

## Level 4 — what an admit does not prove

An admit means each documented name exists as a source item. It does not prove the signature, the docs, or the published crate.

## For agents

1. Read `docs/agents.md`.
2. Extract documented calls from heading `Call`.
3. Look for those names in `src`.
4. On a missing name, refuse.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
