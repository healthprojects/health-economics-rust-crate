---
name: health-economics-rust-crate-skill
description: Use the `health-economics` Rust crate (91 modules of pure calculation functions) for QALYs, DALYs, ICER and net monetary benefit, cost-effectiveness / cost-benefit / budget-impact analysis, probabilistic sensitivity analysis, healthcare operations, digital health product and AI evaluation metrics, and software-engineering analogues (cost of delay, WSJF, DORA, technical debt). Trigger when someone wants to compute or explain one of these from raw numbers, choose the right module, interpret an `Option::None` or a `MoneyError`, or write Rust code that depends on the crate. Not for changing the crate's source; use health-economics-rust-crate-maintainer-skill for that. A full module-picker table is in health-economics-skill/SKILL.md at the repo root.
---

# health-economics-rust-crate-skill: using the `health-economics` crate

`health-economics` (crates.io, version 1.0.x, edition 2024, MSRV 1.99) is a
library of pure functions, one module per metric topic, mirroring the upstream
[Health Economics Metrics](https://github.com/health-economics-metrics/health-economics-metrics)
project. Almost everything is `f64` in and `f64` or `Option<f64>` out.
Three modules use `rusty_money::Money` for exact decimal currency:
`exact_cents_cost_allocation`, `currency_safe_cost_rollup`,
`cross_currency_icer_comparison`. Randomness (probabilistic sensitivity
analysis) is a seeded deterministic generator, so results reproduce.

## Install

```toml
[dependencies]
health-economics = "1"
```

## The canonical chain

```rust
use health_economics::quality_adjusted_life_year as qaly;
use health_economics::incremental_cost_effectiveness_ratio as icer;
use health_economics::net_monetary_benefit as nmb;

let per_patient = qaly::qaly_loss_from_delay(0.5, 0.6, 0.85);
let total = qaly::population_qalys(per_patient, 400.0);          // 50.0 QALYs
let ratio = icer::icer(500_000.0, total).unwrap();               // 10,000 per QALY
assert!(icer::adopt_at_threshold(ratio, 20_000.0));
let benefit = nmb::net_monetary_benefit(total, 500_000.0, 20_000.0);
assert!(nmb::adopt(benefit));
```

Runnable end-to-end examples live in `examples/`:

```sh
cargo run --example qaly_to_decision            # QALYs -> ICER -> NMB -> price
cargo run --example business_case               # Green Book-style financial case
cargo run --example uncertainty_and_information # tornado, PSA, EVPI
cargo run --example screening_and_diagnostics   # why prevalence rules everything
cargo run --example unit_economics              # cloud, inference, LTV/CAC
cargo run --example engineering_economics       # delivery metrics as economics
cargo run                                        # src/main.rs demo
```

## Finding the right module

1. `health-economics-skill/SKILL.md` (repo root) lists every module by theme
   with a one-line description: outcome measures, decision rules and
   thresholds, software engineering economics, and more.
2. `docs/cheat-sheet.md` and `docs/getting-started.md` give a quick map;
   `llms.json` is the machine-readable form.
3. Each module's rustdoc has `## Formula`, `## Why it matters`, an `## Example`
   doctest, a software-engineering connection, pitfalls and sources:
   `cargo doc --open` or <https://docs.rs/health-economics>.
4. `spec/<topic-with-hyphens>.md` is the exact contract (formula and the
   `None`/`Err` condition per function).

## Reading results

- `None` means exactly one thing: the denominator argument was `0.0`. Treat it
  as "undefined for this input" (omit the row), never as 0 or NaN.
- The three `Money` modules return `Result<_, rusty_money::MoneyError>`; an
  `Err` is a real condition (mismatched currencies, empty input, overflow).
- The crate does not validate inputs (non-negative, numerator at most
  denominator); it trusts the caller. Validate upstream.
- Check which count is the denominator. Similar-looking functions in one
  module can divide by different totals (see `patient_reported_outcomes`).
- For exact splits of money, many line items, or multi-currency comparisons use
  the `Money` modules, not plain `f64`.

## Docs map

| Need | Read |
| --- | --- |
| Tutorials (four long-form) | `docs/tutorials/01..04-*.md` |
| Cheat sheet, comparisons, migration | `docs/cheat-sheet.md`, `docs/comparisons.md`, `docs/migration.md` |
| Architecture and decisions | `docs/architecture.md`, `docs/adr/` |
| FAQ and glossary | `FAQ.md`, `GLOSSARY.md` |
| Case studies, notebooks | `docs/case-studies/`, `docs/notebooks/` |
| Licenses (choose any one of seven; SPDX list in `Cargo.toml`) | `LICENSE.md`, `LICENSES/` |

## Troubleshooting

- **`None` back**: a zero denominator; check argument order in `# Arguments`.
- **Wrong magnitude**: check units (per patient vs population, annual vs
  lifetime, rates as fraction or percent) in the rustdoc and spec.
- **Float equality in your tests**: compare with a tolerance
  (`(x - y).abs() < 1e-9`); only `Money` compares exactly.
- **Missing metric**: it is not in the crate; check `spec/README.md`.
