# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and releases follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- CI: bumped the spelling check to `crate-ci/typos@v1.53.0`.

## [1.1.0] - 2026-12-30

### Added

- `referral_to_treatment::incomplete_pathway_performance_percent` for the
  official NHS England 92% operational standard denominator (patients still
  waiting on incomplete pathways at the reporting date).
- `expected_value_of_sample_information::evsi_two_action_normal` for exact
  closed-form EVSI in a two-action conjugate normal-normal decision model.
- Complete associated-function/method entries and full tuple-bearing
  signatures in `llms.json`, enforced by `bin/check-spec-coverage`, along
  with `CITATION.cff` and packaged license verification.
- Post-quantum cryptography inventory in `SECURITY.md` (citing
  `spec/post-quantum-cryptography/index.md` and honoring Rule 12), explicit
  `ring` ban in `deny.toml`, and Rule 11 runtime dependency-tree check in
  `bin/check-spec-coverage`.
- Root `tasks.md` consolidating remaining audit and verification priorities
  (replacing `docs/audits/`).

### Changed

- **Migration (`willingness_to_pay_thresholds::adopt_by_icer`):** now
  evaluates sign-safe strictly positive NMB (`threshold * delta_effect - delta_cost > 0.0`)
  whenever `delta_effect != 0.0` (preserving `None` at `delta_effect == 0.0`).
  Callers passing negative `delta_effect` will now receive the sign-correct
  decision matching `adopt_by_nmb` (e.g. costlier health loss returns
  `Some(false)` instead of `Some(true)`).
- **Migration (`incremental_cost_effectiveness_ratio::classify_quadrant`):**
  equal-cost health loss (`delta_cost == 0.0`, `delta_effect < 0.0`) is now
  classified as `Dominated` rather than `SavingsForLoss`.
- **Migration (`markov_cohort_simulation::simulate_cohort`):** discounts
  each cycle using start-of-cycle elapsed time in years
  (`t * cycle_length_years`) rather than raw cycle index `t`. Annual models
  (`cycle_length_years == 1.0`) are unchanged; callers with sub-annual cycles
  who previously passed a per-cycle rate `r_cycle` as a workaround should now
  pass the effective annual discount rate `(1 + r_cycle)^(1 / cycle_length_years) - 1`.
- **Migration (`exact_cents_cost_allocation::allocate_by_shares`):**
  replaced `rusty-money`'s input-order residue distribution with an exact
  checked integer/Decimal largest-remainder allocator with deterministic
  earliest-index tie-breaking, symmetric negative/refund handling, and
  ISO 4217 0/2/3-decimal currency support. Inputs with fractional
  sub-minor-unit residue (e.g. USD `$0.019`) now return
  `Err(MoneyError::InvalidAmount)` so callers choose an explicit rounding
  policy before allocating.
- **Migration (`dominance_and_efficiency_frontier::efficiency_frontier`):**
  collapses identical `(cost, effect)` coordinates to the lexicographically
  smallest `name` before running dominance and extended-dominance checks,
  retaining distinct collinear interior points (nondecreasing frontier ICERs).
- **Migration (`probabilistic_sensitivity_analysis`):** `Lcg::gamma` now
  returns `f64::NAN` immediately on invalid/non-finite parameters (avoiding
  unbounded recursion) and clamps extreme floating-point underflow for tiny
  valid positive shapes to `f64::MIN_POSITIVE`; `simulate_migration_net_benefits`
  now validates cost parameters before the draw loop even when `n == 0`.
- Qualified `expected_value_of_sample_information::evsi_normal_approximation`
  as a variance-reduction scaling heuristic rather than an exact
  conjugate-normal EVSI formula.
- Replaced `clinical_ai_evaluation::auroc`'s `1e-9` absolute tie tolerance
  and `O(n*m)` pairwise loop with an `O((n+m) log(n+m))` exact-tie sorted
  rank computation (`-0.0 == +0.0`, invariant under strictly positive rescaling).
- Stabilized `discounting_and_time_preference::annuity_present_value` near
  `rate == 0.0` using `ln_1p` and `exp_m1` to prevent catastrophic cancellation.
- Dated NICE policy benchmarks across HTA, severity-modifier, WTP, ICER,
  RTT, and tutorial docs (distinguishing pre-April 2026 £20k–£30k Technology
  Appraisals from April 2026 PMG36 £25k–£35k with committee judgment) and
  labelled simple pass/fail checks as illustrative screening rules.
- Updated `health-economics-skill/SKILL.md`, `skills/`, `CLAUDE.md`, and
  `llms.json` to distinguish all `Option::None` causes (zero denominator,
  empty data, invalid domain parameters, and shape mismatch).
- Upgraded toolchain to Rust 1.101.0 and MSRV to Rust 1.99 (N-2).
- Updated the Creative Commons license option to `CC-BY-SA-4.0` (replacing
  the prior non-commercial variant) across `spec/licenses/index.md`,
  `LICENSES/`, `LICENSE.md`, `Cargo.toml`, `CITATION.cff`, `README.md`,
  `llms.json`, and project documentation.
- Migrated `benches/core.rs` to `criterion` `0.8` (dev-dependency only;
  runtime dependencies remain `rusty-money` and `rust_decimal`).
- Updated GitHub Actions workflows to `actions/checkout@v7`,
  `actions/upload-artifact@v7`, `actions/configure-pages@v6`,
  `actions/deploy-pages@v5`, and `actions/upload-pages-artifact@v5`.

### Fixed

- Included `LICENSES/**/*` and `CITATION.cff` in `Cargo.toml`'s package
  allowlist, repaired YAML syntax, version (`1.1.0`), and CFF 1.2 license
  representation in `CITATION.cff`, and corrected `RELEASING.md` to package
  from a clean committed state.
- Fixed tab indentation in `Makefile`'s `help:` target.
- Scoped `pages: write` and `id-token: write` to the `deploy` job only in
  `.github/workflows/pages.yml` and pinned `crate-ci/typos@v1.51.1` instead
  of `@master` in `.github/workflows/quality.yml`.

## [1.0.3] - 2026-11-19

### Added

- An enforced 100% line, function, and region coverage gate and downloadable
  HTML coverage report in CI.
- A zero-missed mutation-testing gate for the branch-heavy Markov, PSA, and
  efficiency-frontier kernels, plus structural checks for all 91 specs.
- Cross-platform, MSRV, nightly, WASM, dependency, license, advisory, spelling,
  link, cognitive-complexity, and documentation-site automation.
- A searchable mdBook and Pages site, runnable benchmarks, synthetic datasets,
  a Rust notebook, four case studies, contributor templates, and expanded
  tutorial, workshop, course, and publication material.
- Project governance, security, review, release, FAQ, glossary, architecture,
  and architecture-decision documentation.

### Changed

- The local coverage command now uses `cargo-llvm-cov`, matching the coverage
  engine used for the measured threshold.
- Test, benchmark, coverage, CI, package, and MSRV entry points now work around
  incompatible injected test runners consistently.
- The health-economics agent skill now routes every implemented metric module.

### Fixed

- Corrected the README installation version and BSD-3-Clause SPDX label.
- Added missing boundary, shape, interpolation, and deterministic sampler tests
  found by mutation analysis without changing public calculation contracts.

## [1.0.2] - 2026-11-17

### Changed

- Updated release metadata and documentation for the 1.0.2 release.

[Unreleased]: https://github.com/healthprojects/health-economics-rust-crate/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/healthprojects/health-economics-rust-crate/compare/v1.0.3...v1.1.0
[1.0.3]: https://github.com/healthprojects/health-economics-rust-crate/releases/tag/v1.0.3
[1.0.2]: https://github.com/healthprojects/health-economics-rust-crate/releases/tag/v1.0.2
