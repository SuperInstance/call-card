# call-card guide

## Why a call match exists

`agents-lint` checks that `README.md`, `docs/guide.md`, and `docs/agents.md` exist, and that `docs/agents.md` names Call, Success, Failure, Invariants, Out of scope, and a does-not-prove marker. It does not compile the crate and does not check that a documented call exists in source.

`call-card` is that source check.

## Documented call

A documented call is a name in the `## Call` section of `docs/agents.md`. A backticked name followed by `(` counts. An identifier immediately followed by `(` counts.

The next `##` heading ends the Call section.

## Source match

A documented name admits when `src` contains `fn name`, `enum name`, `struct name`, `trait name`, `type name`, or `const name`. `fn assemble` does not match `fn assemble_lifted`.

## Falsifiers

| Case | Result |
|---|---|
| documented call absent from source | refuse |
| present call | admit |
| missing `## Call` | refuse |
| empty Call section | refuse |

## Caller job

1. Point `check_dir` at a crate directory.
2. On `DocumentedCallAbsent`, emit no admit.
3. Do not treat an `agents-lint` pass as this check.
