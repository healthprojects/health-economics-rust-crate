---
name: health-economics-rust-crate-maintainer-skill
description: Maintain the `health-economics` Rust crate itself (healthprojects/health-economics-rust-crate): read the owning spec, change or add a metric module, keep spec, rustdoc, tests, README, llms files and the root skill in sync, run the CI gate, and prepare a release per RELEASING.md. Use whenever editing src/, spec/, docs, Cargo.toml, workflows, or cutting a release in this repo. Not for callers of the crate; use health-economics-rust-crate-skill for that.
---

# health-economics-rust-crate-maintainer-skill

Spec-driven. **`AGENTS.md` is canonical**; `CLAUDE.md` adds a checklist;
`REVIEW.md` is the review guide; `MAINTAINERS.md` has decision-making and
triage; `RELEASING.md` is the release procedure. `spec/` is the source of
truth: read it before touching a formula, and where a file disagrees with the
spec, fix the file or change the spec on purpose in the same commit.

## Layout

| Path | Contents |
| --- | --- |
| `src/*.rs` | one module per topic (91), `lib.rs` (module index by theme), `main.rs` (demo binary) |
| `spec/*.md`, `spec/README.md` | one contract per module (kebab-case), 91 specs plus README |
| `tests/main.rs`, `tests/main/` | single integration test binary |
| `benches/core.rs`, `examples/*.rs` | criterion benches; six runnable examples |
| `bin/` | `ci`, `test`, `check-spec-coverage`, `make-ci-minimum-supported-rust-version`, `test-benchmarks`, `test-coverage` |
| `health-economics-skill/SKILL.md` | module-picker table, must list every module |
| `llms.txt`, `llms.json` | AI-discovery files |
| `docs/` | tutorials, `adr/` (f64, rusty-money, pedantic lints), architecture, mdBook (`book.toml`, `docs/SUMMARY.md`) |
| `.github/workflows/` | `ci.yml`, `quality.yml` (MSRV, nightly, WASM, `cargo audit`, `cargo deny`), `mutation.yml`, `pages.yml` |

Runtime dependencies: `rusty-money` and `rust_decimal` only (`criterion` 0.8
is a benchmark-only dev-dependency). Adding another, changing
the `license` expression or the repo URL (keep `Cargo.toml`, `CITATION.cff`,
`README.md` in agreement), or building a `*.github.io` site needs the user's
approval first.

## Build, test, lint

```sh
make ci                                   # = bin/ci: fmt --check, bin/check-spec-coverage,
                                          #   clippy -D warnings -W cognitive_complexity, bin/test, cargo doc (RUSTDOCFLAGS -D warnings)
bin/test                                  # cargo test --all-targets --all-features + --doc
bin/check-spec-coverage                   # every spec has src module, lib.rs pub mod, and appears in README/llms/skill indexes
make test-coverage                        # cargo-llvm-cov; the gate is 100% line/function/region
make ci-minimum-supported-rust-version    # MSRV 1.99
make test-benchmarks
cargo package --locked                    # packaging check (just package)
```

`justfile` mirrors these (`just ci`, `just specs`, `just msrv`). Lints:
`missing_docs = "deny"`, `clippy::pedantic = "deny"`; scope any `#[allow]`
with a comment saying why. Mutation testing (`.cargo/mutants.toml`,
`mutation.yml`) must stay at zero missed for the Markov, PSA and
efficiency-frontier kernels.

## Changing or adding a metric

Formula, signature, or `None`/`Err` change: update the spec, the function, its
rustdoc (`# Arguments`, `# Returns`, `# Examples`, `# Errors` for Money
modules) and unit tests/doctest together. New module (`docs/` has an ADR trail):

1. `spec/<topic-name>.md`: `Module`, `Status`, `Upstream topic`, `## Contract`
   per function with formula, None/Err condition, worked example.
2. `src/<topic_name>.rs` with rustdoc sections `## Formula`, `## Why it
   matters`, `## Example`, `## Software engineering connection`, `## Pitfalls`,
   `## Sources`, and a trailing `Topic doc:` line. `pub fn`s take `f64`,
   return `Option<f64>` for possible zero denominators, `#[must_use]`.
   Money math uses `rusty_money::Money<'static, iso::Currency>` by name, never a
   local alias. Tests: one per worked-example value, plus
   `zero_denominator_returns_none`; floats compared with a `TOL = 1e-9`
   tolerance, never `assert_eq!`.
3. `pub mod` and theme entry in `src/lib.rs`.
4. Update `README.md` module list and count, `llms.txt`, `llms.json`,
   `health-economics-skill/SKILL.md`, docs indexes; run `bin/check-spec-coverage`.

Conventions: no panics in public functions, `f64::total_cmp` for sorting, no
input validation beyond zero denominators (deliberate scope boundary), body
comments rare.

## Release (RELEASING.md)

Clean worktree on `main`; update `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`,
`llms.json`, `CITATION.cff` for the new version; run `bin/ci`,
`bin/test-coverage`, MSRV check; commit the release changes; run
`cargo package --locked` from the clean commit and verify the unpacked archive
(including `CITATION.cff` and `LICENSES/*/index.md`); create an annotated
`vX.Y.Z` tag; `cargo publish --locked` only from the reviewed tag; push commit
and tag, write GitHub release notes from the changelog, verify docs.rs and
crates.io. Current version 1.1.0. Publishing and pushing are irreversible
external actions and need explicit maintainer authorization. Security reports
follow `SECURITY.md`.

## Pitfalls

- Hard-coded counts (91 modules) in README, llms files and skills must move
  together when a module is added.
- Several sessions may share the checkout; `git status -sb` first, and keep
  unrelated `Cargo.lock` noise out of focused commits.
- Under the `kache` test runner `bin/ci` unsets the runner env var; do not
  remove that guard.
