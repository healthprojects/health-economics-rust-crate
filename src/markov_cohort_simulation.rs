//! # Markov Cohort Simulation
//!
//! The standard HTA modelling technique for interventions whose effects
//! unfold over multiple time periods (cycles): a hypothetical cohort starts
//! entirely in one health state, and each cycle a fixed set of transition
//! probabilities move fractions of the cohort between states. Costs and
//! QALYs accrue each cycle in proportion to how much of the cohort occupies
//! each state, and are discounted back to present value.
//!
//! ## Formula
//!
//! ```text
//! One cycle's cohort update (row-vector x matrix):
//!   new_state[j] = sum_i state[i] * transition_matrix[i][j]
//!
//! One cycle's cost:
//!   cycle_cost = sum_s state[s] * cost_per_cycle[s]
//!
//! One cycle's QALYs:
//!   cycle_qalys = sum_s state[s] * utility[s] * cycle_length_years
//!
//! Full simulation over `cycles` cycles, discounted at annual `discount_rate`:
//!   elapsed_years(t) = t * cycle_length_years   (start-of-cycle convention)
//!   total_discounted_cost  = sum_{t=0}^{cycles-1} cycle_cost(state_t)  / (1+discount_rate)^elapsed_years(t)
//!   total_discounted_qalys = sum_{t=0}^{cycles-1} cycle_qalys(state_t) / (1+discount_rate)^elapsed_years(t)
//!   where state_0 = initial_distribution, state_{t+1} = advance_cohort(state_t, transition_matrix)
//! ```
//!
//! ## Why it matters
//!
//! Most real HTA decisions are not one-shot: a disease progresses, relapses,
//! or kills over years, and a single-period [`crate::cost_effectiveness_analysis`]
//! cannot represent that. A Markov cohort model is how
//! [`crate::health_technology_assessment`] bodies actually simulate a chronic
//! condition — states such as Well, Progressed, and Dead, with transition
//! probabilities calibrated from trial or registry data, run for enough
//! cycles to cover a lifetime horizon, then
//! [discounted][`crate::discounting_and_time_preference`] back to present
//! value like any other multi-year stream.
//!
//! ## Example
//!
//! A 2-state model — `Well` and `Dead` — where 10% of the cohort dies each
//! cycle and `Dead` is absorbing (its self-transition probability is 1.0).
//! The cohort starts entirely `Well`, costs £1,000/cycle while `Well`
//! (£0 once `Dead`), and gains 0.8 QALYs/year while `Well`. Simulated for 3
//! annual cycles at a 3.5% annual discount rate:
//!
//! ```
//! use health_economics::markov_cohort_simulation::simulate_cohort;
//!
//! let initial_distribution = vec![1.0, 0.0]; // [Well, Dead]
//! let transition_matrix = vec![
//!     vec![0.9, 0.1], // Well -> 90% stay Well, 10% die
//!     vec![0.0, 1.0], // Dead -> Dead (absorbing self-loop)
//! ];
//! let cost_per_cycle = vec![1_000.0, 0.0];
//! let utility = vec![0.8, 0.0];
//!
//! let (total_discounted_cost, total_discounted_qalys) = simulate_cohort(
//!     &initial_distribution,
//!     &transition_matrix,
//!     &cost_per_cycle,
//!     &utility,
//!     1.0,
//!     3,
//!     0.035,
//! )
//! .unwrap();
//!
//! assert!((total_discounted_cost - 2_625.708_884_688_091).abs() < 1e-6);
//! assert!((total_discounted_qalys - 2.100_567_107_750_473_3).abs() < 1e-6);
//! ```
//!
//! ## Software engineering connection
//!
//! A Markov cohort model is structurally a state machine with probabilistic
//! transitions, run for a fixed number of ticks, discounting each tick's
//! value. The same shape simulates a user cohort's retention/state
//! transitions over time (see [`crate::retention_and_churn`]) or a reliability
//! model's state transitions accruing cost each tick (see [`crate::dora_metrics`]'s
//! downtime-harm framing) — "what fraction of users/systems are in which
//! state this period, and what does that cost or earn us" is the same
//! question whether the states are clinical or operational.
//!
//! ## Pitfalls
//!
//! - **Transition probabilities that don't sum to 1 per row** silently
//!   produce a cohort that "leaks" or "grows" mass. This module does not
//!   validate that rows sum to 1 (matching this crate's usual
//!   trust-the-caller's-inputs convention) — a caller should check this
//!   themselves before trusting the output.
//! - **Too coarse a cycle length** relative to how fast the modelled disease
//!   actually progresses biases results; a `cycle_length_years` much longer
//!   than the disease's real dynamics understates transitions that happen
//!   mid-cycle.
//! - **Mixing per-cycle and annual rates**: `transition_matrix` and
//!   `cost_per_cycle` are supplied per cycle, whereas `discount_rate` is an
//!   annual rate applied using elapsed time `t * cycle_length_years`.
//! - **Forgetting an absorbing state's self-loop.** An absorbing state (such
//!   as `Dead`) needs a self-transition probability of exactly 1.0 — omit it
//!   and cohort mass vanishes from the model after one cycle in that state.
//!
//! ## Sources
//!
//! - Sonnenberg FA, Beck JR. "Markov models in medical decision making: a
//!   practical guide." `Med Decis Making`. 1993;13(4):322-38.
//! - Briggs A, Sculpher M. "An introduction to Markov modelling for economic
//!   evaluation." `Pharmacoeconomics`. 1998;13(4):397-409.
//!
//! Topic doc: health-economics-metrics/topics/markov-cohort-simulation.md

/// Advances the cohort one cycle: `new_state[j] = sum_i state[i] * transition_matrix[i][j]`.
///
/// # Arguments
///
/// * `state` — the cohort's distribution across states this cycle (fractions
///   or counts, one entry per state).
/// * `transition_matrix` — one row per state; row `i` gives the
///   probabilities of moving from state `i` to every state `j`.
///
/// # Returns
///
/// The cohort's distribution next cycle, or `None` if
/// `transition_matrix.len() != state.len()`, or any row's length
/// `!= state.len()`.
///
/// # Examples
///
/// ```
/// use health_economics::markov_cohort_simulation::advance_cohort;
///
/// let state = vec![1.0, 0.0];
/// let transition_matrix = vec![vec![0.9, 0.1], vec![0.0, 1.0]];
/// let next = advance_cohort(&state, &transition_matrix).unwrap();
/// assert!((next[0] - 0.9).abs() < 1e-9);
/// assert!((next[1] - 0.1).abs() < 1e-9);
/// ```
#[must_use]
pub fn advance_cohort(state: &[f64], transition_matrix: &[Vec<f64>]) -> Option<Vec<f64>> {
    let n = state.len();
    if transition_matrix.len() != n || transition_matrix.iter().any(|row| row.len() != n) {
        return None;
    }
    Some(advance_cohort_well_shaped(state, transition_matrix))
}

fn advance_cohort_well_shaped(state: &[f64], transition_matrix: &[Vec<f64>]) -> Vec<f64> {
    (0..state.len())
        .map(|j| {
            state
                .iter()
                .zip(transition_matrix)
                .map(|(value, row)| value * row[j])
                .sum()
        })
        .collect()
}

/// One cycle's cost: `sum_s state[s] * cost_per_cycle[s]`.
///
/// # Arguments
///
/// * `state` — the cohort's distribution across states this cycle.
/// * `cost_per_cycle` — the cost incurred per unit of cohort occupying each
///   state, for one cycle.
///
/// # Returns
///
/// The cycle's total cost, or `None` if `cost_per_cycle.len() != state.len()`.
///
/// # Examples
///
/// ```
/// use health_economics::markov_cohort_simulation::cycle_cost;
///
/// let state = vec![0.9, 0.1];
/// let cost_per_cycle = vec![1_000.0, 0.0];
/// let cost = cycle_cost(&state, &cost_per_cycle).unwrap();
/// assert!((cost - 900.0).abs() < 1e-9);
/// ```
#[must_use]
pub fn cycle_cost(state: &[f64], cost_per_cycle: &[f64]) -> Option<f64> {
    if state.len() != cost_per_cycle.len() {
        return None;
    }
    Some(weighted_sum(state, cost_per_cycle))
}

/// One cycle's QALYs: `sum_s state[s] * utility[s] * cycle_length_years`.
///
/// # Arguments
///
/// * `state` — the cohort's distribution across states this cycle.
/// * `utility` — the health-state utility (0-1 scale) of each state.
/// * `cycle_length_years` — the length of one cycle, in years (e.g. `1.0`
///   for an annual cycle).
///
/// # Returns
///
/// The cycle's total QALYs, or `None` if `utility.len() != state.len()`.
///
/// # Examples
///
/// ```
/// use health_economics::markov_cohort_simulation::cycle_qalys;
///
/// let state = vec![0.9, 0.1];
/// let utility = vec![0.8, 0.0];
/// let qalys = cycle_qalys(&state, &utility, 1.0).unwrap();
/// assert!((qalys - 0.72).abs() < 1e-9);
/// ```
#[must_use]
pub fn cycle_qalys(state: &[f64], utility: &[f64], cycle_length_years: f64) -> Option<f64> {
    if state.len() != utility.len() {
        return None;
    }
    Some(weighted_sum(state, utility) * cycle_length_years)
}

fn weighted_sum(weights: &[f64], values: &[f64]) -> f64 {
    weights.iter().zip(values).map(|(w, v)| w * v).sum()
}

/// Runs a full multi-cycle Markov cohort simulation, discounting each
/// cycle's cost and QALYs back to present value using elapsed time in years.
///
/// Each cycle `t = 0..cycles`: the current state's cost and QALYs are
/// computed (via [`cycle_cost`] and [`cycle_qalys`]), discounted at
/// start-of-cycle elapsed time `t * cycle_length_years` by
/// `1 / (1 + discount_rate)^(t * cycle_length_years)`, and added to the
/// running totals; then the cohort is advanced (via [`advance_cohort`]) to
/// the next cycle's state. State transitions and `cost_per_cycle` remain on
/// the caller's per-cycle time basis.
///
/// # Migration note
///
/// Earlier versions raised `1 + discount_rate` to the raw cycle index `t`
/// instead of `t * cycle_length_years`. Annual models
/// (`cycle_length_years == 1.0`) are unaffected. Callers with non-annual
/// cycles who previously worked around the bug by passing a per-cycle
/// discount rate `r_cycle` should now pass the effective annual discount
/// rate `(1.0 + r_cycle).powf(1.0 / cycle_length_years) - 1.0` (e.g. `0.035`
/// directly for a 3.5% annual reference-case rate).
///
/// # Arguments
///
/// * `initial_distribution` — the cohort's starting distribution across
///   states (cycle `t = 0`).
/// * `transition_matrix` — one row per state; row `i` gives the
///   probabilities of moving from state `i` to every state `j` in one cycle.
/// * `cost_per_cycle` — the cost incurred per unit of cohort occupying each
///   state, for one cycle.
/// * `utility` — the health-state utility (0-1 scale) of each state.
/// * `cycle_length_years` — the length of one cycle, in years.
/// * `cycles` — the number of cycles to simulate (`t = 0..cycles`).
/// * `discount_rate` — annual discount rate as a fraction (e.g. `0.035`).
///
/// # Returns
///
/// `Some((total_discounted_cost, total_discounted_qalys))`, or `None` if
/// `initial_distribution`, `transition_matrix`, `cost_per_cycle`, or
/// `utility` have mismatched shapes.
///
/// # Examples
///
/// ```
/// use health_economics::markov_cohort_simulation::simulate_cohort;
///
/// let initial_distribution = vec![1.0, 0.0];
/// let transition_matrix = vec![vec![0.9, 0.1], vec![0.0, 1.0]];
/// let cost_per_cycle = vec![1_000.0, 0.0];
/// let utility = vec![0.8, 0.0];
///
/// let (cost, qalys) = simulate_cohort(
///     &initial_distribution,
///     &transition_matrix,
///     &cost_per_cycle,
///     &utility,
///     1.0,
///     3,
///     0.035,
/// )
/// .unwrap();
/// assert!((cost - 2_625.708_884_688_091).abs() < 1e-6);
/// assert!((qalys - 2.100_567_107_750_473_3).abs() < 1e-6);
///
/// // Half-year cycles with 21% annual discount rate: second cycle is at t = 0.5 years
/// // (divisor = 1.21^0.5 = 1.1).
/// let (half_cost, half_qalys) = simulate_cohort(
///     &[1.0],
///     &[vec![1.0]],
///     &[100.0],
///     &[1.0],
///     0.5,
///     2,
///     0.21,
/// )
/// .unwrap();
/// assert!((half_cost - 190.909_091).abs() < 1e-6);
/// assert!((half_qalys - 0.954_545).abs() < 1e-6);
/// ```
#[must_use]
pub fn simulate_cohort(
    initial_distribution: &[f64],
    transition_matrix: &[Vec<f64>],
    cost_per_cycle: &[f64],
    utility: &[f64],
    cycle_length_years: f64,
    cycles: usize,
    discount_rate: f64,
) -> Option<(f64, f64)> {
    let n = initial_distribution.len();
    if transition_matrix.len() != n
        || transition_matrix.iter().any(|row| row.len() != n)
        || cost_per_cycle.len() != n
        || utility.len() != n
    {
        return None;
    }

    let mut state = initial_distribution.to_vec();
    let mut total_discounted_cost = 0.0;
    let mut total_discounted_qalys = 0.0;

    for t in 0..cycles {
        // Shapes were validated above and the internal transition preserves
        // state length, so the cycle calculations are infallible here.
        let cost = weighted_sum(&state, cost_per_cycle);
        let qalys = weighted_sum(&state, utility) * cycle_length_years;
        // `cycles` is a small human-scale cycle count (single/double digits
        // to low hundreds for a lifetime horizon), well within f64's 52-bit
        // mantissa. Discount using elapsed time in years (start-of-cycle).
        #[allow(clippy::cast_precision_loss)]
        let elapsed_years = t as f64 * cycle_length_years;
        let discount_factor = 1.0 / (1.0 + discount_rate).powf(elapsed_years);
        total_discounted_cost += cost * discount_factor;
        total_discounted_qalys += qalys * discount_factor;
        state = advance_cohort_well_shaped(&state, transition_matrix);
    }

    Some((total_discounted_cost, total_discounted_qalys))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-6;

    fn worked_example_inputs() -> (Vec<f64>, Vec<Vec<f64>>, Vec<f64>, Vec<f64>) {
        (
            vec![1.0, 0.0],
            vec![vec![0.9, 0.1], vec![0.0, 1.0]],
            vec![1_000.0, 0.0],
            vec![0.8, 0.0],
        )
    }

    #[test]
    fn advance_cohort_moves_ten_percent_to_dead() {
        let (state, transition_matrix, _, _) = worked_example_inputs();
        let next = advance_cohort(&state, &transition_matrix).unwrap();
        assert!((next[0] - 0.9).abs() < TOL, "got {next:?}");
        assert!((next[1] - 0.1).abs() < TOL, "got {next:?}");
    }

    #[test]
    fn advance_cohort_none_on_shape_mismatch() {
        let state = vec![1.0, 0.0];
        let bad_matrix = vec![vec![0.9, 0.1]]; // only one row for a 2-state cohort
        assert!(advance_cohort(&state, &bad_matrix).is_none());

        let bad_row_matrix = vec![vec![0.9, 0.1, 0.0], vec![0.0, 1.0]];
        assert!(advance_cohort(&state, &bad_row_matrix).is_none());
    }

    #[test]
    fn cycle_cost_weights_by_state_occupancy() {
        let (_, _, cost_per_cycle, _) = worked_example_inputs();
        let state = vec![0.9, 0.1];
        let cost = cycle_cost(&state, &cost_per_cycle).unwrap();
        assert!((cost - 900.0).abs() < TOL, "got {cost}");
    }

    #[test]
    fn cycle_cost_none_on_shape_mismatch() {
        assert!(cycle_cost(&[1.0, 0.0], &[1_000.0]).is_none());
    }

    #[test]
    fn cycle_qalys_weights_by_state_and_utility() {
        let (_, _, _, utility) = worked_example_inputs();
        let state = vec![0.9, 0.1];
        let qalys = cycle_qalys(&state, &utility, 1.0).unwrap();
        assert!((qalys - 0.72).abs() < TOL, "got {qalys}");
    }

    #[test]
    fn cycle_qalys_scale_with_nonannual_cycle_length() {
        let qalys = cycle_qalys(&[0.75, 0.25], &[0.8, 0.2], 0.5).unwrap();
        assert!((qalys - 0.325).abs() < TOL, "got {qalys}");
    }

    #[test]
    fn cycle_qalys_none_on_shape_mismatch() {
        assert!(cycle_qalys(&[1.0, 0.0], &[0.8], 1.0).is_none());
    }

    // Worked example: 2-state Well/Dead model, 3 annual cycles at 3.5%
    // discount, reproduced exactly from the module doc's doctest.
    #[test]
    fn worked_example_simulate_cohort_matches_doctest() {
        let (initial_distribution, transition_matrix, cost_per_cycle, utility) =
            worked_example_inputs();
        let (cost, qalys) = simulate_cohort(
            &initial_distribution,
            &transition_matrix,
            &cost_per_cycle,
            &utility,
            1.0,
            3,
            0.035,
        )
        .unwrap();
        assert!((cost - 2_625.708_884_688_091).abs() < TOL, "got {cost}");
        assert!((qalys - 2.100_567_107_750_473_3).abs() < TOL, "got {qalys}");
    }

    #[test]
    fn simulate_cohort_none_on_shape_mismatch() {
        let initial_distribution = vec![1.0, 0.0];
        let transition_matrix = vec![vec![0.9, 0.1], vec![0.0, 1.0]];
        let bad_cost = vec![1_000.0]; // wrong length
        let utility = vec![0.8, 0.0];
        assert!(
            simulate_cohort(
                &initial_distribution,
                &transition_matrix,
                &bad_cost,
                &utility,
                1.0,
                3,
                0.035
            )
            .is_none()
        );

        assert!(
            simulate_cohort(
                &initial_distribution,
                &transition_matrix,
                &[1_000.0, 0.0],
                &[0.8],
                1.0,
                3,
                0.035
            )
            .is_none()
        );

        let bad_matrix_count = vec![vec![1.0, 0.0]];
        assert!(
            simulate_cohort(
                &initial_distribution,
                &bad_matrix_count,
                &[1_000.0, 0.0],
                &utility,
                1.0,
                3,
                0.035
            )
            .is_none()
        );

        let bad_matrix_row = vec![vec![1.0], vec![0.0, 1.0]];
        assert!(
            simulate_cohort(
                &initial_distribution,
                &bad_matrix_row,
                &[1_000.0, 0.0],
                &utility,
                1.0,
                3,
                0.035
            )
            .is_none()
        );
    }

    /// Independent derivation for sub-annual cycles: 1 absorbing state,
    /// £100/cycle, utility 1.0, 2 half-year cycles, 21% annual rate.
    /// Start-of-cycle times are 0.0 and 0.5 years, so the second divisor is
    /// `1.21^0.5 = 1.1`, giving £190.909091 and 0.954545 QALYs.
    #[test]
    fn half_year_cycles_discount_by_elapsed_years() {
        let (cost, qalys) =
            simulate_cohort(&[1.0], &[vec![1.0]], &[100.0], &[1.0], 0.5, 2, 0.21).unwrap();
        let expected_cost = 100.0 + 100.0 / 1.1;
        let expected_qalys = 0.5 + 0.5 / 1.1;
        assert!((cost - expected_cost).abs() < 1e-9, "got {cost}");
        assert!((qalys - expected_qalys).abs() < 1e-9, "got {qalys}");
        assert!((cost - 190.909_091).abs() < TOL);
        assert!((qalys - 0.954_545).abs() < TOL);

        // Zero discount in the same half-year fixture gives exact undiscounted totals.
        let (undisc_cost, undisc_qalys) =
            simulate_cohort(&[1.0], &[vec![1.0]], &[100.0], &[1.0], 0.5, 2, 0.0).unwrap();
        assert!((undisc_cost - 200.0).abs() < 1e-9);
        assert!((undisc_qalys - 1.0).abs() < 1e-9);
    }

    /// Quarterly cycles at 16% annual rate (1.16^0.25 per step) match a direct
    /// sum over elapsed years 0.0, 0.25, 0.5, 0.75.
    #[test]
    fn quarterly_cycles_match_direct_elapsed_year_sum() {
        let rate = 0.16_f64;
        let (cost, qalys) =
            simulate_cohort(&[1.0], &[vec![1.0]], &[250.0], &[0.8], 0.25, 4, rate).unwrap();
        let expected_cost: f64 = (0..4)
            .map(|t| 250.0 / (1.0 + rate).powf(f64::from(t) * 0.25))
            .sum();
        let expected_qalys: f64 = (0..4)
            .map(|t| 0.2 / (1.0 + rate).powf(f64::from(t) * 0.25))
            .sum();
        assert!((cost - expected_cost).abs() < 1e-9);
        assert!((qalys - expected_qalys).abs() < 1e-9);
    }

    #[test]
    fn zero_cycles_returns_zero_totals() {
        let (initial_distribution, transition_matrix, cost_per_cycle, utility) =
            worked_example_inputs();
        let (cost, qalys) = simulate_cohort(
            &initial_distribution,
            &transition_matrix,
            &cost_per_cycle,
            &utility,
            1.0,
            0,
            0.035,
        )
        .unwrap();
        assert!((cost - 0.0).abs() < TOL, "got {cost}");
        assert!((qalys - 0.0).abs() < TOL, "got {qalys}");
    }
}
