# call-card agent contract

## Call

- `check_dir(path) -> Result<CardReport, CardError>`
- `check_calls(agents_md, source) -> Result<CardReport, CardError>`
- `call_section(agents_md) -> Result<&str, CardError>`
- `documented_calls(call_body) -> Vec<DocumentedCall>`

Read `docs/agents.md`. Match documented calls to `src`. Do not treat a docs-presence lint as this check.

## Success

`Ok(CardReport { admitted: true, ... })` means every documented call exists in source.

A present call admits.

## Failure

| Error | Meaning |
|---|---|
| `CardError::MissingAgentsMd` | `docs/agents.md` was absent |
| `CardError::MissingCallHeading` | heading `Call` was absent |
| `CardError::EmptyCallSection` | the Call section named no call |
| `CardError::Unreadable` | a required path could not be read |
| `CardError::DocumentedCallAbsent` | a documented call was absent from source |

On any error, emit no admit. A documented call absent from source refuses.

## Invariants

- Documented calls come from heading `Call`.
- The README is not a substitute for `docs/agents.md`.
- A present call admits.
- A documented call absent from source refuses.
- This crate does not compile the crate under check.

## Out of scope

Docs-presence lint, compiling the crate, running tests, fetching crates.io, and judging whether an agent will follow the contract.

## Does not prove

An admit does not prove that the documented signature matches source.

An admit does not prove that published docs match the working tree.

A docs-presence pass does not prove that a documented call exists in source.

An admit does not prove that an agent will follow the contract.
