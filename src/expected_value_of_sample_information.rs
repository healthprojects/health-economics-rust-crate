//! # Expected Value of Sample Information (EVSI)
//!
//! EVSI is the value of a *specific proposed study* — a given design, a given
//! sample size — before it is run, as opposed to expected value of perfect
//! information (EVPI), which prices eliminating all uncertainty outright.
//! EVSI answers the question a research funder actually faces: "is *this*
//! trial, at *this* size, worth its cost?"
//!
//! Because a finite sample can only partially resolve uncertainty, EVSI is
//! always less than or equal to EVPI — a calculation that produces
//! `EVSI > EVPI` is a modeling bug, not a real result.
//!
//! ## Formula
//!
//! ```text
//! General:
//! EVSI(n) = E_data[ max_d E_θ|data[NB(d,θ)] ]  −  max_d E_θ[NB(d,θ)]
//!   (nested expectation: outer over possible study results, inner over the
//!   posterior belief about θ after seeing that result — usually estimated by
//!   nested Monte Carlo or Gaussian approximation over PSA draws)
//!
//! Exact two-action conjugate normal-normal EVSI (actions with net benefit 0 and θ,
//! prior θ ~ Normal(μ, σ²), study sample size n, prior-equivalent sample size n0 = σ_data² / σ²):
//!   s(n)    = σ × sqrt(n / (n + n0))               (preposterior mean SD)
//!   EVSI(n) = s(n) × [ φ(|μ|/s(n)) − (|μ|/s(n)) × (1 − Φ(|μ|/s(n))) ]
//!   (When μ = 0, EVSI(n) = EVPI × sqrt(n / (n + n0)), so at n = n0, EVSI ≈ 70.71% of EVPI.)
//!
//! Heuristic variance-reduction scaling (NOT exact conjugate-normal EVSI):
//!   EVSI_heuristic(n) = EVPI × n / (n + n0)
//!   (Returns 50% of EVPI at n = n0 — understates the centered two-action normal
//!   model and overstates far-off-center cases; do not use alone for study funding.)
//!
//! ENBS(n) = EVSI(n) − Cost(n)
//! Population EVSI = per-decision EVSI × decisions affected
//! ```
//!
//! ## Why it matters
//!
//! EVPI tells you the ceiling on what any research could be worth; it never
//! tells you whether the trial in front of you clears the bar. A national
//! research funder choosing between a 50-patient pilot and a 500-patient
//! definitive trial needs to know how much *each specific design* is worth,
//! not just the value of omniscience. EVSI supplies that number, and because
//! it scales with sample size, it lets a funder find the sample size that
//! maximizes expected net benefit rather than guessing.
//!
//! Distinguishing a **model-based EVSI** (such as [`evsi_two_action_normal`]
//! for a two-action conjugate normal-normal problem, or nested Monte Carlo /
//! Jalal & Alarid-Escudero's Gaussian approximation for multi-parameter
//! models) from a back-of-the-envelope **scaling heuristic**
//! ([`evsi_normal_approximation`]) matters directly for commissioning
//! decisions: for a centered two-action normal model with `n = n0`, exact
//! EVSI is `sqrt(1/2) ≈ 70.71%` of EVPI, whereas `n / (n + n0)` returns
//! `50%` — a study costing `60%` of EVPI flips from fund to reject between
//! the two.
//!
//! ## Example
//!
//! First, a model-based two-action conjugate normal-normal EVSI calculation
//! (incremental net benefit `θ ~ Normal(0, £3,008,000²)` so `EVPI ≈ £1.2M`,
//! proposed pilot `n = 50` with `n0 = 50`), contrasted with the illustrative
//! `n / (n + n0)` heuristic scaling rule:
//!
//! ```rust
//! use health_economics::expected_value_of_sample_information::{
//!     evsi_normal_approximation, evsi_two_action_normal,
//!     expected_net_benefit_of_sampling, population_evsi,
//! };
//!
//! // Model-based two-action normal EVSI (centered prior, n = n0 = 50):
//! // Exact EVSI is sqrt(0.5) ≈ 70.71% of EVPI.
//! let prior_sd = 1_200_000.0 * (2.0 * std::f64::consts::PI).sqrt();
//! let exact_evsi = evsi_two_action_normal(0.0, prior_sd, 50.0, 50.0).unwrap();
//! assert!((exact_evsi - 1_200_000.0 * 0.5_f64.sqrt()).abs() < 1e-3);
//!
//! // Against a £720,000 study (60% of EVPI), model-based ENBS is positive:
//! let model_enbs = expected_net_benefit_of_sampling(exact_evsi, 720_000.0);
//! assert!(model_enbs > 0.0);
//!
//! // By contrast, the n / (n + n0) scaling heuristic returns 50% (£600,000)
//! // at n = n0 and is illustrative only — not a substitute for model-based EVSI.
//! let heuristic = evsi_normal_approximation(1_200_000.0, 50.0, 75.0).unwrap();
//! assert!((heuristic - 480_000.0).abs() < 1e-9);
//!
//! // Scaling a per-decision EVSI across 3 regional trusts:
//! let population = population_evsi(exact_evsi, 3.0);
//! assert!((population - exact_evsi * 3.0).abs() < 1e-6);
//! ```
//!
//! ## Software engineering connection
//!
//! - **Sample-size-as-investment decision.** A 50-user beta and a
//!   5,000-user staged rollout are different "studies" with different EVSIs
//!   and different costs — EVSI lets you compare them on the same basis
//!   instead of defaulting to "more data is always better."
//! - **ENBS, not EVSI alone, is the commissioning test.** A study with high
//!   EVSI but a cost that eats most of it is a weak proposal; the decision
//!   rule is expected net benefit of sampling, exactly as a business case
//!   nets benefit against cost rather than reporting benefit alone.
//! - **Diminishing returns are explicit.** Both the exact normal EVSI and
//!   scaling heuristics exhibit diminishing marginal returns to sample size.
//!
//! ## Pitfalls
//!
//! - **Treating the `n / (n + n0)` heuristic as exact conjugate-normal EVSI.**
//!   Even inside a conjugate normal-normal model, the linear variance-share
//!   formula `EVPI × n / (n + n0)` does not match exact EVSI (at `n = n0`
//!   with zero prior mean, exact EVSI is `70.71%` of EVPI, not `50%`; when
//!   the prior mean is far from the decision boundary, exact EVSI can be
//!   much lower than `50%`). Use [`evsi_two_action_normal`] for two-action
//!   normal problems and nested Monte Carlo or Gaussian approximation for
//!   general models.
//! - **Comparing EVSI to cash cost alone.** EVSI must be weighed against the
//!   *full* cost of the study, including its own decision-delay cost, not
//!   just the study's invoice.
//! - **Treating `EVSI > EVPI` as a real finding.** EVSI can never exceed EVPI
//!   by construction; a calculation that produces this is a modeling bug, not
//!   a discovery.
//!
//! ## Sources
//!
//! - Jalal H, Alarid-Escudero F. "A Gaussian Approximation Approach for Value
//!   of Information Analysis." Medical Decision Making 2018;38(2):174-185.
//!   <https://journals.sagepub.com/doi/10.1177/0272989X17715627>
//! - Ades AE, Lu G, Claxton K. "Expected value of sample information
//!   calculations in medical decision modeling." Medical Decision Making
//!   2004;24(2):207-27.
//! - Willan AR, Pinto EM. "The value of information and optimal clinical
//!   trial design." Statistics in Medicine 2005;24(12):1791-806.
//! - Strong M, Oakley JE. "When is a model-based value of information
//!   analysis feasible?" Medical Decision Making 2014.
//!
//! Topic doc: health-economics-metrics/topics/expected-value-of-sample-information.md

use std::f64::consts::{PI, SQRT_2};

/// Heuristic EVSI scaling rule: `EVPI × n / (n + n0)`.
///
/// **Important qualification:** despite its historical name (retained for
/// backwards compatibility), this is a simple **variance-reduction scaling
/// heuristic**, *not* an exact conjugate-normal EVSI formula. In a centered
/// two-action conjugate normal-normal model (`NB ∈ {0, θ}`, `θ ~ N(0, σ²)`),
/// exact EVSI scales as `EVPI × sqrt(n / (n + n0))` (≈ 70.71% of EVPI when
/// `n = n0`, versus 50% from this heuristic), and off-center priors depend
/// on how far the prior mean sits from the decision boundary.
///
/// Do not rely on this heuristic alone to make study-funding decisions. For
/// a two-action conjugate normal-normal problem, use
/// [`evsi_two_action_normal`]; for nonlinear or multi-parameter models, use
/// nested Monte Carlo or a Gaussian approximation over PSA draws (Jalal &
/// Alarid-Escudero, 2018).
///
/// # Arguments
///
/// * `evpi` — expected value of perfect information for the same decision,
///   in currency units.
/// * `sample_size` — proposed study's sample size `n`.
/// * `prior_equivalent_sample_size` — `n0`, the imaginary sample size that
///   would carry the same information as the current prior.
///
/// # Returns
///
/// `Some(evpi * sample_size / (sample_size + prior_equivalent_sample_size))`,
/// or `None` if `sample_size + prior_equivalent_sample_size` is `0.0` (the
/// ratio is undefined).
///
/// # Examples
///
/// ```rust
/// use health_economics::expected_value_of_sample_information::evsi_normal_approximation;
///
/// // Illustrative heuristic scaling: 1,200,000 × 50 / (50 + 75) = £480,000.
/// let heuristic = evsi_normal_approximation(1_200_000.0, 50.0, 75.0).unwrap();
/// assert!((heuristic - 480_000.0).abs() < 1e-9);
///
/// // A zero total sample size is undefined.
/// assert!(evsi_normal_approximation(1_200_000.0, 0.0, 0.0).is_none());
/// ```
#[must_use]
pub fn evsi_normal_approximation(
    evpi: f64,
    sample_size: f64,
    prior_equivalent_sample_size: f64,
) -> Option<f64> {
    let denominator = sample_size + prior_equivalent_sample_size;
    if denominator == 0.0 {
        None
    } else {
        Some(evpi * sample_size / denominator)
    }
}

/// Complementary error function `erfc(x)` for `x >= 0` via Abramowitz &
/// Stegun 7.1.26 (maximum absolute error `< 1.5e-7`, branchless on `x >= 0`).
fn erfc_nonnegative(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    poly * (-x * x).exp()
}

/// Standard normal linear loss integral `L(z) = φ(z) − z × (1 − Φ(z))` for `z >= 0`.
fn standard_normal_linear_loss(z: f64) -> f64 {
    let phi = (-0.5 * z * z).exp() / (2.0 * PI).sqrt();
    let upper_tail = 0.5 * erfc_nonnegative(z / SQRT_2);
    (phi - z * upper_tail).max(0.0)
}

/// Exact EVSI for a two-action conjugate normal-normal decision model.
///
/// Models a decision between a baseline action (incremental net benefit `0`)
/// and an intervention whose uncertain incremental net benefit has prior
/// `θ ~ Normal(prior_mean, prior_sd²)`. A proposed study of size
/// `sample_size` observing sample mean `X̄ | θ ~ Normal(θ, σ_data² / n)` has
/// prior-equivalent sample size `n0 = σ_data² / prior_sd²`.
///
/// The preposterior mean has standard deviation
/// `s = prior_sd × sqrt(n / (n + n0))`, yielding exact closed-form EVSI:
/// `EVSI(n) = s × [ φ(|prior_mean| / s) − (|prior_mean| / s) × (1 − Φ(|prior_mean| / s)) ]`.
///
/// For a centered prior (`prior_mean == 0.0`), this reduces to
/// `EVPI × sqrt(n / (n + n0))` (about `70.71%` of EVPI at `n = n0`). For an
/// off-center prior, EVSI reflects the probability that sample data will
/// shift the posterior mean across the zero decision boundary.
///
/// # Arguments
///
/// * `prior_mean` — prior mean of incremental net benefit `μ` (currency).
/// * `prior_sd` — prior standard deviation `σ > 0` (currency).
/// * `sample_size` — proposed study sample size `n >= 0`.
/// * `prior_equivalent_sample_size` — `n0 = σ_data² / prior_sd² > 0`.
///
/// # Returns
///
/// `Some(evsi)` in currency units (`Some(0.0)` when `sample_size == 0.0`),
/// or `None` when `prior_sd <= 0.0`, `sample_size < 0.0`, or
/// `prior_equivalent_sample_size <= 0.0`.
///
/// # Examples
///
/// ```rust
/// use health_economics::expected_value_of_sample_information::evsi_two_action_normal;
///
/// // Centered two-action normal model with n = n0: EVSI = EVPI × sqrt(0.5) ≈ 70.71% of EVPI.
/// let evpi_unit = 1.0 / (2.0 * std::f64::consts::PI).sqrt();
/// let centered = evsi_two_action_normal(0.0, 1.0, 50.0, 50.0).unwrap();
/// assert!((centered / evpi_unit - 0.5_f64.sqrt()).abs() < 1e-9);
///
/// // Off-center prior (1 SD above decision boundary, n = n0 = 10):
/// // EVSI ≈ 0.025127 (≈ 30.16% of EVPI ≈ 0.083315).
/// let off_center = evsi_two_action_normal(1.0, 1.0, 10.0, 10.0).unwrap();
/// assert!((off_center - 0.025_127_238).abs() < 1e-6);
/// ```
#[must_use]
pub fn evsi_two_action_normal(
    prior_mean: f64,
    prior_sd: f64,
    sample_size: f64,
    prior_equivalent_sample_size: f64,
) -> Option<f64> {
    if prior_sd <= 0.0 || sample_size < 0.0 || prior_equivalent_sample_size <= 0.0 {
        return None;
    }
    if sample_size == 0.0 {
        return Some(0.0);
    }
    let preposterior_sd =
        prior_sd * (sample_size / (sample_size + prior_equivalent_sample_size)).sqrt();
    let z = prior_mean.abs() / preposterior_sd;
    Some(preposterior_sd * standard_normal_linear_loss(z))
}

/// Expected net benefit of sampling: `EVSI − Cost(n)`.
///
/// The actual commissioning test for a proposed study — not EVSI alone, since
/// a study with high EVSI but a cost that eats most of it is a weak proposal.
/// Supply a model-based EVSI (e.g. from [`evsi_two_action_normal`] or nested
/// Monte Carlo), not an unvalidated heuristic, when making funding decisions.
///
/// # Arguments
///
/// * `evsi` — expected value of sample information for the proposed study, in
///   currency units.
/// * `study_cost` — the study's full cost, in the same currency units.
///
/// # Returns
///
/// `evsi − study_cost`; positive means the study is worth funding.
///
/// # Examples
///
/// ```rust
/// use health_economics::expected_value_of_sample_information::expected_net_benefit_of_sampling;
///
/// // EVSI of £480,000 minus a £120,000 pilot cost: ENBS = £360,000.
/// let enbs = expected_net_benefit_of_sampling(480_000.0, 120_000.0);
/// assert!((enbs - 360_000.0).abs() < 1e-9);
/// ```
#[must_use]
pub fn expected_net_benefit_of_sampling(evsi: f64, study_cost: f64) -> f64 {
    evsi - study_cost
}

/// Population EVSI: per-decision EVSI scaled by the number of decisions the
/// study's information would affect.
///
/// # Arguments
///
/// * `per_decision_evsi` — EVSI for one decision instance, in currency units.
/// * `decisions_affected` — number of decisions the study informs (e.g. the
///   number of similar procurement decisions across regional trusts).
///
/// # Returns
///
/// Population EVSI in the same currency units.
///
/// # Examples
///
/// ```rust
/// use health_economics::expected_value_of_sample_information::population_evsi;
///
/// // £480,000 per decision across 3 regional trusts = £1,440,000.
/// let population = population_evsi(480_000.0, 3.0);
/// assert!((population - 1_440_000.0).abs() < 1e-9);
/// ```
#[must_use]
pub fn population_evsi(per_decision_evsi: f64, decisions_affected: f64) -> f64 {
    per_decision_evsi * decisions_affected
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-9;

    /// Heuristic scaling: 1,200,000 × 50 / (50 + 75) = 1,200,000 × 0.4 = £480,000.
    #[test]
    fn evsi_normal_approximation_is_480_000() {
        let evsi = evsi_normal_approximation(1_200_000.0, 50.0, 75.0).unwrap();
        assert!((evsi - 480_000.0).abs() < TOL, "got {evsi}");
    }

    /// ENBS = 480,000 − 120,000 = £360,000.
    #[test]
    fn enbs_is_360_000() {
        let enbs = expected_net_benefit_of_sampling(480_000.0, 120_000.0);
        assert!((enbs - 360_000.0).abs() < TOL, "got {enbs}");
    }

    /// Population EVSI across 3 regional trusts: £1,440,000.
    #[test]
    fn population_evsi_is_1_440_000() {
        let population = population_evsi(480_000.0, 3.0);
        assert!((population - 1_440_000.0).abs() < TOL, "got {population}");
    }

    // Heuristic scaling always satisfies EVSI <= EVPI for non-negative sample sizes.
    #[test]
    fn evsi_never_exceeds_evpi() {
        let evsi = evsi_normal_approximation(1_200_000.0, 50.0, 75.0).unwrap();
        assert!(evsi <= 1_200_000.0);
    }

    /// Audit counterexample: centered two-action conjugate normal-normal model
    /// with n = n0 has exact EVSI = EVPI * sqrt(0.5) ≈ 70.71% of EVPI, while
    /// the heuristic gives 50%, flipping the decision for a study costing 60% of EVPI.
    #[test]
    fn two_action_normal_centered_matches_sqrt_scaling_and_contrasts_heuristic() {
        let prior_sd = 100.0;
        let evpi = prior_sd / (2.0 * PI).sqrt();
        let exact = evsi_two_action_normal(0.0, prior_sd, 50.0, 50.0).unwrap();
        let expected = evpi * 0.5_f64.sqrt();
        assert!((exact - expected).abs() < 1e-12, "got {exact}");
        assert!((exact / evpi - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);

        let heuristic = evsi_normal_approximation(evpi, 50.0, 50.0).unwrap();
        assert!((heuristic / evpi - 0.5).abs() < TOL);

        let study_cost = 0.60 * evpi;
        assert!(expected_net_benefit_of_sampling(exact, study_cost) > 0.0);
        assert!(expected_net_benefit_of_sampling(heuristic, study_cost) < 0.0);
    }

    /// Off-center two-action conjugate normal-normal case where distance from
    /// the decision boundary reduces EVSI below 50% of EVPI, plus sign symmetry.
    #[test]
    fn two_action_normal_off_center_matches_independent_derivation() {
        // Prior θ ~ N(1, 1), n = n0 = 10 -> s = sqrt(0.5), z = sqrt(2).
        // Exact analytical value: sqrt(0.5) * (φ(sqrt(2)) - sqrt(2) * (1 - Φ(sqrt(2))))
        // ≈ 0.02512723846244785 (≈ 30.159% of EVPI ≈ 0.0833154705876863).
        let pos = evsi_two_action_normal(1.0, 1.0, 10.0, 10.0).unwrap();
        let neg = evsi_two_action_normal(-1.0, 1.0, 10.0, 10.0).unwrap();
        assert!((pos - 0.025_127_238).abs() < 1e-6, "got {pos}");
        assert!((pos - neg).abs() < 1e-12);

        // Exact EVPI for N(1, 1) is L(1) ≈ 0.08331547; EVSI is strictly below EVPI
        // and approaches EVPI as sample_size -> infinity.
        let evpi_off_center = 0.083_315_47;
        assert!(pos < evpi_off_center);
        let large_n = evsi_two_action_normal(1.0, 1.0, 1e9, 10.0).unwrap();
        assert!((large_n - evpi_off_center).abs() < 1e-5);
        assert!(large_n <= evpi_off_center + 1e-6);
    }

    /// Boundary and invalid parameter cases for both EVSI functions.
    #[test]
    fn edge_cases_zero_and_invalid_parameters() {
        assert!(evsi_normal_approximation(1_200_000.0, 0.0, 0.0).is_none());
        assert_eq!(evsi_two_action_normal(1.0, 2.0, 0.0, 10.0), Some(0.0));
        assert!(evsi_two_action_normal(0.0, 0.0, 10.0, 10.0).is_none());
        assert!(evsi_two_action_normal(0.0, -1.0, 10.0, 10.0).is_none());
        assert!(evsi_two_action_normal(0.0, 1.0, -5.0, 10.0).is_none());
        assert!(evsi_two_action_normal(0.0, 1.0, 10.0, 0.0).is_none());
        assert!(evsi_two_action_normal(0.0, 1.0, 10.0, -1.0).is_none());
    }
}
