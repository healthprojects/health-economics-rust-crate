# Tasks

Prioritized backlog distilled from the November 2026 code, production-readiness,
security, benchmark, and quality audits (replacing the archived reports formerly
under `docs/audits/`).

## Summary and advice

All 13 production-readiness findings from the 25 November 2026 audit (P1 items
01–06 and P2 items 07–13) and the repository-local engineering, testing,
documentation, and compliance items from the 19 November 2026 audit are
implemented in `1.1.0`, alongside post-quantum cryptographic inventory
enforcement (`spec/post-quantum-cryptography/index.md`) and Criterion 0.8
benchmarks.

The highest-value remaining work is **independent verification outside the local
checkout**: hosted CI execution across all platforms, a fresh full mutation run
after the `1.1.0` formula changes, and independent domain/scientific validation
of the full 91-topic catalog.

---

## Remaining tasks (prioritized)

### P1 — Verification and scientific assurance

- [ ] **Run and verify hosted GitHub Actions CI across all workflows**
  - Verify `ci.yml` (format, lint, test, docs, MSRV `1.99`/`1.100`, 100%
    coverage), `quality.yml` (Linux/macOS/Windows, nightly, WASM, online
    `cargo audit`, `cargo deny check`, `typos`, `lychee` link checks), and
    `pages.yml` (`cargo doc` + `mdbook build` + GitHub Pages deployment) on
    hosted runners.
- [ ] **Run a fresh full `cargo-mutants` pass after the `1.1.0` changes**
  - Re-verify zero missed mutants across the Markov, PSA, and
    efficiency-frontier kernels (previously 273 mutants: 259 caught, 12
    timeout-detected, 2 unviable, 0 missed on 2026-11-19).
  - Review newly modified branch-heavy functions (`allocate_by_shares`,
    `auroc`, `evsi_two_action_normal`, `adopt_by_icer`, `efficiency_frontier`)
    to decide whether to expand `.cargo/mutants.toml` coverage.
- [ ] **Conduct independent scientific review of all 91 topics**
  - Local verification sampled selected domain methods against primary sources
    (NHS England RTT guidance, NICE PMG36, Hanley & McNeil, Jalal &
    Alarid-Escudero). An independent health-economics / biostatistics review
    across all 91 contracts and worked examples remains open.

### P2 — Supply-chain, security, and release hygiene

- [ ] **Evaluate full commit-SHA pinning for GitHub Actions**
  - Workflow actions are updated to current major releases (`actions/checkout@v7`,
    `actions/upload-artifact@v7`, `actions/configure-pages@v6`,
    `actions/deploy-pages@v5`, `actions/upload-pages-artifact@v5`,
    `crate-ci/typos@v1.53.0`) and `pages.yml` permissions are scoped so `build`
    only holds `contents: read`.
  - Optionally pin third-party actions to reviewed 40-character commit SHAs
    with version comments and verify Dependabot continues proposing upgrades.
- [ ] **Run online `cargo audit` and `lychee` link checks before each release**
  - Sandbox/offline checks cannot fetch the latest RustSec advisory database or
    validate external HTTP links (NHS England, NICE, SPDX, journal DOIs).
- [ ] **Refresh Criterion 0.8 benchmark orientation baseline**
  - `benches/core.rs` measures scalar NMB, 40-cycle two-state Markov cohort
    simulation, and 10,000-draw migration PSA via `criterion` 0.8 (`make
    test-benchmarks`).
  - Prior orientation point (Apple Silicon, Rust 1.100.0, 2026-11-19):
    ~0.64 ns/call scalar NMB, ~668 ns/run Markov, ~0.21 ms/run PSA. Compare
    runs on the same machine and toolchain when investigating regressions; do
    not enforce flaky wall-clock thresholds in shared CI.

### P3 — Owner and external actions (outside repository source)

These require repository-owner credentials, account settings, or explicit
maintainer policy decisions and cannot be completed solely by editing code:

- [ ] **GitHub repository settings**: enable GitHub Pages and GitHub
  Discussions (templates are already in `.github/`), configure repository
  topics, and create milestones/project boards once real issues exist.
- [ ] **Funding configuration**: add `.github/FUNDING.yml` only if/when the
  owner specifies a sponsorship platform and account.
- [ ] **Community promotion**: submit the Awesome Rust PR draft and publish
  release/blog/talk/video material from `docs/community/promotion-kit.md` when
  ready; add real testimonials only with written user consent; adopt
  Hacktoberfest labels only in years with maintainer review capacity.
- [ ] **Evaluate optional API/dependency expansions (requires maintainer approval)**:
  - `serde` serialization feature (no serialization contract exists yet).
  - `no_std` support split (exact-money dependencies currently require `std`).
  - External `proptest` / `cargo-fuzz` harnesses (deterministic invariant and
    stress suites currently cover algebraic properties and edge cases without
    adding dependencies).
  - FFI / Python (`pyo3`) bindings or an interactive WASM web playground.

---

## Completed audit items

### Production-readiness audit (2026-11-25) — all 13 items completed in `1.1.0`

- [x] **01 (P1) Sign-safe ICER adoption & quadrant classification** —
  `adopt_by_icer` uses strictly positive NMB for nonzero effects;
  `classify_quadrant` classifies equal-cost health loss as `Dominated`.
- [x] **02 (P1) Elapsed-year Markov discounting** — `simulate_cohort` discounts
  by `t * cycle_length_years` rather than raw cycle index `t`.
- [x] **03 (P1) Exact largest-remainder money allocation** —
  `allocate_by_shares` uses checked integer/Decimal largest-remainder arithmetic
  with deterministic earliest-index tie-breaking, symmetric refund support,
  0/2/3-decimal ISO 4217 support, and rejects sub-minor-unit residue with
  `MoneyError::InvalidAmount`.
- [x] **04 (P1) Official NHS RTT incomplete-pathway denominator** — added
  `incomplete_pathway_performance_percent` and routed standard/tutorial/skill
  examples through it while keeping `rtt_performance_percent` explicitly
  labelled for completed pathways.
- [x] **05 (P1) Duplicate-coordinate collapse on efficiency frontier** —
  `efficiency_frontier` collapses identical `(cost, effect)` coordinates to the
  lexicographically smallest name before dominance/extended-dominance pruning.
- [x] **06 (P1) Exact two-action conjugate-normal EVSI** — added
  `evsi_two_action_normal` and qualified `evsi_normal_approximation` as a
  variance-reduction heuristic.
- [x] **07 (P2) Exact-tie `O((n+m) log(n+m))` AUROC** — removed the `1e-9`
  absolute tie tolerance and quadratic pairwise loop in `clinical_ai_evaluation::auroc`.
- [x] **08 (P2) Numerically stable near-zero annuity discounting** —
  `annuity_present_value` uses `ln_1p` and `exp_m1` near `rate == 0.0`.
- [x] **09 (P2) PSA boundary guards** — `Lcg::gamma` guards invalid/non-finite
  parameters (no unbounded recursion) and clamps extreme positive underflow to
  `f64::MIN_POSITIVE`; `simulate_migration_net_benefits` validates cost
  parameters even when `n == 0`.
- [x] **10 (P2) Dated payer guidance** — dated NICE Technology Appraisal
  benchmarks (pre-April 2026 £20k–£30k vs April 2026 PMG36 £25k–£35k with
  committee judgment) and labelled pass/fail checks as illustrative screening
  rules.
- [x] **11 (P2) Complete AI-discovery signatures & `Option::None` taxonomy** —
  all 475+ callable spec headings (including methods and tuple signatures) are
  verified verbatim in `llms.json` by `bin/check-spec-coverage`, and agent docs
  distinguish zero denominator, empty data, invalid domain parameters, and
  shape mismatch.
- [x] **12 (P2) Release packaging & valid `CITATION.cff`** — `Cargo.toml`
  packages `LICENSES/**/*` and `CITATION.cff`; `bin/check-spec-coverage`
  validates `CITATION.cff` YAML/CFF 1.2 fields, version sync, and `LICENSE.md`
  links; `RELEASING.md` packages from a clean commit.
- [x] **13 (P2) Workflow permissions & pinning** — scoped `pages: write` and
  `id-token: write` to `deploy` only in `pages.yml`, replaced
  `crate-ci/typos@master` with `v1.51.1`, and updated GitHub Actions to current
  major versions.

### Repository quality, security, and licensing updates

- [x] **100% line, function, and region coverage** enforced via
  `bin/test-coverage` (`cargo-llvm-cov`), plus `bin/ci` formatting, pedantic
  Clippy, cognitive complexity, doctests, rustdoc `-D warnings`, and spec
  coverage gates.
- [x] **Documentation & learning suite**: mdBook (`docs/SUMMARY.md`), getting
  started, four tutorials, four case studies, six runnable examples, synthetic
  datasets, Rust notebook, FAQ, glossary, architecture, three ADRs, comparisons,
  migration guide, cheat sheet, workshop/course/talk/video/podcast outlines.
- [x] **License alignment**: updated the Creative Commons license option to
  `CC-BY-SA-4.0` (replacing the prior non-commercial variant)
  across `spec/licenses/index.md`, `LICENSES/`, `LICENSE.md`, `Cargo.toml`,
  `CITATION.cff`, `README.md`, `llms.json`, and documentation.
- [x] **Post-quantum cryptography inventory (`spec/post-quantum-cryptography/index.md`)**:
  documented empty cryptographic surface in `SECURITY.md` (honoring Rule 12),
  banned `ring` in `deny.toml`, and enforced Rule 11 in `bin/check-spec-coverage`
  against the runtime dependency tree.
- [x] **Criterion 0.8 benchmarks**: migrated `benches/core.rs` to `criterion` 0.8
  (dev-dependency only).

---

## Explicitly rejected / non-applicable suggestions

Carried forward from the 2026-11-19 audit disposition so they are not re-raised
without a new requirement:

- **`#[non_exhaustive]` on closed contract types** — restricts downstream
  construction and exhaustive matching without benefit.
- **Const generics, builders, proc macros, custom derives, async APIs** — pure
  synchronous scalar/slice formulas gain complexity with no ergonomic benefit.
- **Replacing specified `Option` returns with custom error enums** — breaks
  spec contracts (`Money` APIs already return `Result<_, MoneyError>`).
- **Per-module Cargo feature flags** — no compile-time or binary-size need.
- **Third-party analytics, automated AI reviewers/translators, OpenAPI/Swagger**
  — pure Rust calculation library with no HTTP API or telemetry surface.

---

## Security review checklist (per release)

Verify before cutting a release:

- [ ] No `unsafe` code was introduced.
- [ ] Public functions cannot panic for inputs permitted by their specs.
- [ ] Slice and matrix shapes are checked before indexing.
- [ ] Float ordering uses `total_cmp` where `NaN` could otherwise panic.
- [ ] Exact money never passes through binary floating point.
- [ ] Runtime dependencies remain minimal (`rusty-money`, `rust_decimal`),
      locked, audited (`cargo audit`), and policy-checked (`cargo deny check`).
- [ ] Runtime dependency tree contains no unexpected cryptographic crates
      (enforced by `bin/check-spec-coverage` Rule 11 check).
- [ ] CI actions are least-privilege and do not expose secrets to untrusted
      code.
- [ ] Examples and documentation contain no real patient data, credentials,
      tokens, or confidential commercial inputs.
- [ ] Resource use remains bounded for caller-controlled collection sizes, or
      limitations are documented.
- [ ] Private vulnerability reporting instructions in `SECURITY.md` remain
      valid.
