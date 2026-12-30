# Spec: Expected Value of Sample Information (EVSI)

- **Module**: [`src/expected_value_of_sample_information.rs`](../src/expected_value_of_sample_information.rs)
- **Status**: implemented
- **Upstream topic**: `health-economics-metrics/topics/expected-value-of-sample-information.md`

See [`spec/README.md`](README.md) for what belongs in this file versus in
the module's rustdoc.

## Contract

### `evsi_normal_approximation(evpi: f64, sample_size: f64, prior_equivalent_sample_size: f64) -> Option<f64>`

- Formula: `evpi × sample_size / (sample_size + prior_equivalent_sample_size)`
  — a **heuristic** variance-reduction scaling rule, **not** an exact
  conjugate-normal EVSI formula. In a centered two-action conjugate
  normal-normal model (`NB ∈ {0, θ}`, `θ ~ N(0, σ²)`), exact EVSI scales
  with `sqrt(n / (n + n0))` (≈ 70.71% of EVPI when `n = n0`), whereas this
  heuristic returns `n / (n + n0)` (50%), which can flip a study-funding
  decision. Use `evsi_two_action_normal` for the two-action conjugate
  normal-normal model, or nested Monte Carlo / Gaussian approximation
  methods (e.g. Jalal & Alarid-Escudero, 2018) for general decision models.
- Returns `None` iff `sample_size + prior_equivalent_sample_size == 0.0`
  (the ratio is undefined).
- Worked example: `evsi_normal_approximation(1_200_000.0, 50.0, 75.0) == Some(480_000.0)`;
  `evsi_normal_approximation(1_200_000.0, 0.0, 0.0).is_none()`

### `evsi_two_action_normal(prior_mean: f64, prior_sd: f64, sample_size: f64, prior_equivalent_sample_size: f64) -> Option<f64>`

- Formula (exact two-action conjugate normal-normal EVSI; baseline net
  benefit `0`, intervention incremental net benefit `θ ~ Normal(prior_mean, prior_sd²)`,
  study of size `sample_size` with prior-equivalent sample size
  `prior_equivalent_sample_size = σ_data² / prior_sd²`):
  - When `sample_size == 0.0`, returns `Some(0.0)`.
  - Otherwise, preposterior mean standard deviation is
    `s = prior_sd × sqrt(sample_size / (sample_size + prior_equivalent_sample_size))`,
    and `EVSI = s × L(|prior_mean| / s)` where `L(z) = φ(z) − z × (1 − Φ(z))`
    is the standard normal linear loss integral (`φ` is the standard normal
    PDF, `Φ` is the standard normal CDF, computed via Abramowitz & Stegun
    7.1.26 with absolute error `< 1.5e-7` and exact at `z = 0`).
- Returns `None` iff `prior_sd <= 0.0`, `sample_size < 0.0`, or
  `prior_equivalent_sample_size <= 0.0`.
- Worked example: centered case (`prior_mean = 0.0`, `prior_sd = 1.0`,
  `sample_size = 50.0`, `prior_equivalent_sample_size = 50.0`) gives
  `EVSI = (1 / sqrt(2π)) × sqrt(0.5) ≈ 0.282_094_792` (`70.71%` of
  `EVPI = 1 / sqrt(2π) ≈ 0.398_942_280`); off-center case
  (`prior_mean = 1.0`, `prior_sd = 1.0`, `sample_size = 10.0`,
  `prior_equivalent_sample_size = 10.0`) gives `EVSI ≈ 0.025_127_238`
  (`≈ 30.16%` of `EVPI ≈ 0.083_315_471`).

### `expected_net_benefit_of_sampling(evsi: f64, study_cost: f64) -> f64`

- Formula: `evsi − study_cost`
- Total function: never returns `None`. Positive means the study is worth
  funding when `evsi` comes from a valid model-based EVSI calculation.
- Worked example: `expected_net_benefit_of_sampling(480_000.0, 120_000.0) == 360_000.0`

### `population_evsi(per_decision_evsi: f64, decisions_affected: f64) -> f64`

- Formula: `per_decision_evsi × decisions_affected`
- Total function: never returns `None`.
- Worked example: `population_evsi(480_000.0, 3.0) == 1_440_000.0`

## Invariants

- `EVSI ≤ EVPI` always, by construction: for `evsi_normal_approximation`,
  `sample_size / (sample_size + prior_equivalent_sample_size) ∈ [0, 1]` for
  non-negative inputs; for `evsi_two_action_normal`, `0 <= s < prior_sd`
  and `s × L(|μ| / s)` is strictly increasing in `s`, so `0 <= EVSI < EVPI`
  for every finite positive `sample_size`.
- Centered two-action symmetry: when `prior_mean == 0.0`,
  `evsi_two_action_normal(0.0, σ, n, n0) == (σ / sqrt(2π)) × sqrt(n / (n + n0))`.
- Sign symmetry: `evsi_two_action_normal(μ, σ, n, n0) == evsi_two_action_normal(-μ, σ, n, n0)`.
