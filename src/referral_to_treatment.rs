//! # Referral to Treatment (RTT)
//!
//! Referral to treatment is the elapsed time from a GP's referral to the
//! start of consultant-led treatment. The NHS Constitution sets the
//! operational standard on **incomplete pathways** (patients still waiting
//! at the reporting date): **at least 92% of incomplete pathways should
//! have been waiting less than 18 weeks**. RTT is the single most
//! politically visible operational metric in the English NHS.
//!
//! Every week a patient waits is health lost — the wait is spent in a worse
//! health state — and often cost gained as conditions deteriorate.
//!
//! ## Formula
//!
//! ```text
//! Official NHS RTT performance (incomplete pathways, 92% standard):
//!   incomplete_pathway_performance = waiting_within_18_weeks / total_incomplete_pathways × 100
//!
//! Descriptive completed-pathway statistic (not the 92% standard denominator):
//!   completed_pathway_performance  = treated_within_18_weeks / total_treated × 100
//!
//! Waiting-time health cost per patient = wait duration × (utility_treated − utility_waiting)
//!
//! Pathway view: RTT = Σ stage durations
//! ```
//!
//! Legend:
//! - `incomplete_pathway_performance` — percentage of patients still
//!   waiting at the reporting date who have waited under 18 weeks (official
//!   NHS England operational standard: ≥ 92%).
//! - `completed_pathway_performance` — descriptive percentage of patients
//!   who started treatment within 18 weeks during the period; cannot
//!   establish 92% standard compliance because it omits the overdue backlog.
//! - `wait duration` — time spent waiting, in years for QALY math.
//! - `utility_waiting` / `utility_treated` — health-state quality weights
//!   while waiting vs once treated (1 = perfect health).
//! - stage durations — referral triage → first appointment → diagnostics →
//!   decision → treatment; improve the longest queue, not the busiest stage.
//!
//! ## Why it matters
//!
//! Trusts that miss RTT targets face regulatory scrutiny, intervention, and
//! reputational damage; the national waiting list is a front-page number.
//! Software that saves time anywhere in the referral-to-treatment pathway —
//! triage, diagnostics turnaround, clinic capacity, scheduling — directly
//! mitigates the operational and financial consequences of failing the
//! standard, which is why RTT impact is a first-class benefit line in NHS
//! digital business cases.
//!
//! ## Example
//!
//! A specialty treats 5,000 pathway patients/year; mean wait 24 weeks;
//! waiting utility 0.68 vs treated 0.80. Digital triage plus
//! straight-to-test protocols remove 5 weeks of pure queueing:
//!
//! ```rust
//! use health_economics::referral_to_treatment::{
//!     incomplete_pathway_performance_percent, meets_rtt_standard, monetized_value,
//!     qaly_gain_from_wait_reduction,
//! };
//!
//! // QALY gain = 5,000 × (5/52) × (0.80 − 0.68) = 57.7 QALYs/year.
//! let q = qaly_gain_from_wait_reduction(5_000.0, 5.0, 0.80, 0.68);
//! assert!((q - 57.7).abs() < 0.05);
//!
//! // Monetized at historical pre-April 2026 illustrative £20k–£30k/QALY ≈ £1.15M–£1.73M/year.
//! assert!((monetized_value(q, 20_000.0) - 1_150_000.0).abs() < 10_000.0);
//! assert!((monetized_value(q, 30_000.0) - 1_730_000.0).abs() < 10_000.0);
//!
//! // Official NHS 92% standard uses incomplete pathways (patients still waiting):
//! // 4,600 of 5,000 incomplete pathways within 18 weeks is exactly 92%.
//! let p = incomplete_pathway_performance_percent(4_600.0, 5_000.0).unwrap();
//! assert_eq!(p, 92.0);
//! assert!(meets_rtt_standard(p));
//! ```
//!
//! — plus governance value from meeting the standard that no spreadsheet
//! fully captures.
//!
//! ## Software engineering connection
//!
//! - RTT is a **lead-time metric over a multi-stage queue** — the hospital's
//!   version of commit-to-production lead time (DORA).
//! - The improvement method is identical: instrument every stage, find where
//!   calendar time pools (nearly always handoffs and queues, not clinical
//!   work), and remove wait states.
//! - Typical software wins: e-triage that routes referrals in hours instead
//!   of weekly batches, diagnostic-results push instead of follow-up
//!   appointments, automated straight-to-test criteria.
//! - Value the improvement with cost of delay denominated in QALYs/week.
//!
//! ## Pitfalls
//!
//! - **Reporting completed-pathway percentages as 92% standard compliance**:
//!   NHS England assesses the 92% operational standard against **incomplete
//!   pathways** (patients still waiting at the reporting date). A service
//!   can treat 95% of its completed patients within 18 weeks while 40% of
//!   its outstanding waiting list is already overdue — always use
//!   [`incomplete_pathway_performance_percent`] for compliance reporting.
//! - **Improving a stage that isn't the constraint** — cutting
//!   first-appointment waits while diagnostics queues grow just moves the
//!   pool.
//! - **Gaming**: pathway resets and clock pauses can improve reported RTT
//!   without treating anyone sooner; audit the underlying distribution.
//! - **Claiming the whole pathway improvement** for one tool when several
//!   changes landed together — attribution needs a comparator.
//!
//! ## Sources
//!
//! - NHS England, RTT Statistics User Guidance (incomplete-pathway 92%
//!   operational standard definition).
//!   <https://www.england.nhs.uk/statistics/statistical-work-areas/rtt-waiting-times/rtt-statistics-user-guidance/>
//! - NHS England, RTT waiting times statistics.
//!   <https://www.england.nhs.uk/statistics/statistical-work-areas/rtt-waiting-times/>
//! - NHS England, elective care recovery plan.
//!   <https://www.england.nhs.uk/coronavirus/publication/delivery-plan-for-tackling-the-covid-19-backlog-of-elective-care/>
//!
//! Topic doc: health-economics-metrics/topics/referral-to-treatment.md

/// The NHS Constitution RTT operational standard: at least 92% of patients
/// on **incomplete pathways** (still waiting to start consultant-led
/// treatment at the reporting date) should have been waiting less than
/// 18 weeks.
///
/// A percentage (`92.0`). Incomplete-pathway performance at or above this
/// threshold meets the operational standard.
pub const RTT_STANDARD_PERCENT: f64 = 92.0;

/// Official NHS England RTT performance on **incomplete pathways**
/// (patients still waiting at the reporting date), as a percentage.
///
/// `waiting_within_18_weeks ÷ total_incomplete_pathways × 100`. This is the
/// official reporting population for the NHS Constitution 92% operational
/// standard ([`RTT_STANDARD_PERCENT`] / [`meets_rtt_standard`]). Do not
/// substitute completed-pathway counts ([`rtt_performance_percent`]), which
/// can mask an overdue waiting list.
///
/// # Arguments
///
/// * `waiting_within_18_weeks` — patients on incomplete pathways (still
///   waiting at the reporting date) whose elapsed wait is under 18 weeks.
/// * `total_incomplete_pathways` — total patients on incomplete pathways
///   (still waiting at the reporting date).
///
/// # Returns
///
/// `Some(percentage)`, or `None` when `total_incomplete_pathways == 0.0`
/// (no outstanding pathways, so the percentage is undefined).
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::{
///     incomplete_pathway_performance_percent, meets_rtt_standard,
/// };
///
/// // 4,600 of 5,000 incomplete pathways within 18 weeks → 92.0% (meets standard).
/// let p = incomplete_pathway_performance_percent(4_600.0, 5_000.0).unwrap();
/// assert_eq!(p, 92.0);
/// assert!(meets_rtt_standard(p));
///
/// // 60 of 100 outstanding pathways within 18 weeks → 60.0% (fails standard).
/// let backlog = incomplete_pathway_performance_percent(60.0, 100.0).unwrap();
/// assert_eq!(backlog, 60.0);
/// assert!(!meets_rtt_standard(backlog));
///
/// // Zero outstanding pathways: undefined.
/// assert_eq!(incomplete_pathway_performance_percent(0.0, 0.0), None);
/// ```
#[must_use]
pub fn incomplete_pathway_performance_percent(
    waiting_within_18_weeks: f64,
    total_incomplete_pathways: f64,
) -> Option<f64> {
    if total_incomplete_pathways == 0.0 {
        None
    } else {
        Some(waiting_within_18_weeks / total_incomplete_pathways * 100.0)
    }
}

/// Descriptive **completed-pathway** RTT percentage (patients who started
/// treatment during the period within 18 weeks ÷ total treated × 100).
///
/// **Not the official NHS England 92% operational standard.** NHS England
/// assesses 92% standard compliance against **incomplete pathways** (patients
/// still waiting at the reporting date) — use
/// [`incomplete_pathway_performance_percent`] before passing a figure to
/// [`meets_rtt_standard`]. This function is retained for callers who
/// specifically need the descriptive completed-pathway statistic.
///
/// # Arguments
///
/// * `treated_within_18_weeks` — patients who started treatment within 18
///   weeks of referral during the period.
/// * `total_treated` — all patients who started treatment in the period
///   (completed pathways).
///
/// # Returns
///
/// `Some(percentage)`, or `None` when no patients were treated (the
/// percentage is undefined).
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::rtt_performance_percent;
///
/// // Descriptive completed-pathway statistic: 95 of 100 treated within 18 weeks → 95.0%.
/// assert_eq!(rtt_performance_percent(95.0, 100.0), Some(95.0));
///
/// // Nobody treated: undefined.
/// assert_eq!(rtt_performance_percent(0.0, 0.0), None);
/// ```
#[must_use]
pub fn rtt_performance_percent(treated_within_18_weeks: f64, total_treated: f64) -> Option<f64> {
    if total_treated == 0.0 {
        None
    } else {
        Some(treated_within_18_weeks / total_treated * 100.0)
    }
}

/// Whether an **incomplete-pathway** RTT performance percentage meets the
/// official NHS England 92% operational standard.
///
/// Supply the percentage computed by
/// [`incomplete_pathway_performance_percent`] (patients still waiting at the
/// reporting date), not the completed-pathway descriptive statistic from
/// [`rtt_performance_percent`].
///
/// # Arguments
///
/// * `performance_percent` — incomplete-pathway RTT performance as a
///   percentage (see [`incomplete_pathway_performance_percent`]).
///
/// # Returns
///
/// `true` when `performance_percent ≥ 92.0`
/// ([`RTT_STANDARD_PERCENT`]); exactly 92% meets the standard.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::meets_rtt_standard;
///
/// assert!(meets_rtt_standard(92.0));
/// assert!(!meets_rtt_standard(91.9));
/// ```
#[must_use]
pub fn meets_rtt_standard(performance_percent: f64) -> bool {
    performance_percent >= RTT_STANDARD_PERCENT
}

/// Waiting-time health cost per patient, in QALYs.
///
/// Wait duration (years) × (utility treated − utility waiting): the health
/// forgone by spending the wait in the worse state.
///
/// # Arguments
///
/// * `wait_duration_years` — wait length in years (5 weeks = `5.0 / 52.0`).
/// * `utility_treated` — health-state utility once treated (worked example:
///   0.80).
/// * `utility_waiting` — health-state utility while waiting (worked example:
///   0.68).
///
/// # Returns
///
/// QALYs lost per patient over the wait.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::waiting_health_cost_qalys;
///
/// // A 5-week wait at 0.68 instead of 0.80: (5/52) × 0.12 ≈ 0.0115 QALYs.
/// let q = waiting_health_cost_qalys(5.0 / 52.0, 0.80, 0.68);
/// assert!((q - 5.0 / 52.0 * 0.12).abs() < 1e-9);
/// ```
#[must_use]
pub fn waiting_health_cost_qalys(
    wait_duration_years: f64,
    utility_treated: f64,
    utility_waiting: f64,
) -> f64 {
    wait_duration_years * (utility_treated - utility_waiting)
}

/// Annual QALY gain from removing weeks of pure queueing across a cohort.
///
/// Patients × (weeks removed / 52) × (utility treated − utility waiting).
/// The division by 52 converts weeks to years so the result is in QALYs.
///
/// # Arguments
///
/// * `patients_per_year` — pathway patients per year who benefit (worked
///   example: 5,000).
/// * `weeks_removed` — weeks of queueing removed per patient (worked
///   example: 5).
/// * `utility_treated` — utility once treated (worked example: 0.80).
/// * `utility_waiting` — utility while waiting (worked example: 0.68).
///
/// # Returns
///
/// QALYs gained per year across the cohort.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::qaly_gain_from_wait_reduction;
///
/// // 5,000 × (5/52) × (0.80 − 0.68) = 57.7 QALYs/year.
/// let q = qaly_gain_from_wait_reduction(5_000.0, 5.0, 0.80, 0.68);
/// assert!((q - 57.7).abs() < 0.05);
/// ```
#[must_use]
pub fn qaly_gain_from_wait_reduction(
    patients_per_year: f64,
    weeks_removed: f64,
    utility_treated: f64,
    utility_waiting: f64,
) -> f64 {
    patients_per_year * (weeks_removed / 52.0) * (utility_treated - utility_waiting)
}

/// Monetized health value of QALYs at a willingness-to-pay threshold.
///
/// # Arguments
///
/// * `qalys` — health gain in QALYs.
/// * `threshold_per_qaly` — willingness-to-pay per QALY in £ (e.g.
///   pre-April 2026 NICE TA historical range £20,000–£30,000, or April 2026
///   PMG36 range £25,000–£35,000).
///
/// # Returns
///
/// Health value in £: `qalys × threshold_per_qaly`.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::monetized_value;
///
/// // 57.7 QALYs/year at historical £20k–£30k/QALY ≈ £1.15M–£1.73M/year.
/// assert!((monetized_value(57.7, 20_000.0) - 1_154_000.0).abs() < 1e-6);
/// assert!((monetized_value(57.7, 30_000.0) - 1_731_000.0).abs() < 1e-6);
/// ```
#[must_use]
pub fn monetized_value(qalys: f64, threshold_per_qaly: f64) -> f64 {
    qalys * threshold_per_qaly
}

/// Pathway view: total RTT is the sum of stage durations.
///
/// Stages run referral triage → first appointment → diagnostics → decision →
/// treatment. Use consistent units (typically weeks).
///
/// # Arguments
///
/// * `stage_durations` — duration of each pathway stage (e.g. weeks).
///
/// # Returns
///
/// The total pathway duration; `0.0` for an empty pathway.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::total_pathway_duration;
///
/// // Five stages totalling 24 weeks — matching the worked example's mean wait.
/// let stages = [1.0, 6.0, 9.0, 2.0, 6.0];
/// assert_eq!(total_pathway_duration(&stages), 24.0);
/// ```
#[must_use]
pub fn total_pathway_duration(stage_durations: &[f64]) -> f64 {
    stage_durations.iter().sum()
}

/// The longest stage — improve the longest queue, not the busiest stage.
///
/// Calendar time pools in handoffs and queues, not clinical work; the
/// constraint is the stage where the most time sits.
///
/// # Arguments
///
/// * `stage_durations` — duration of each pathway stage (e.g. weeks).
///
/// # Returns
///
/// `Some(longest duration)`, or `None` for an empty pathway.
///
/// # Examples
///
/// ```rust
/// use health_economics::referral_to_treatment::longest_stage;
///
/// // The 9-week diagnostics queue is the stage to improve.
/// let stages = [1.0, 6.0, 9.0, 2.0, 6.0];
/// assert_eq!(longest_stage(&stages), Some(9.0));
///
/// // An empty pathway has no longest stage.
/// assert_eq!(longest_stage(&[]), None);
/// ```
#[must_use]
pub fn longest_stage(stage_durations: &[f64]) -> Option<f64> {
    stage_durations.iter().copied().fold(None, |m, d| match m {
        None => Some(d),
        Some(b) => Some(if d > b { d } else { b }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-9;

    /// Removing 5 weeks of queueing for 5,000 patients/year at utilities
    /// 0.80 treated vs 0.68 waiting: 5,000 × (5/52) × 0.12 = 57.7 QALYs/year.
    #[test]
    fn wait_reduction_yields_57_7_qalys_per_year() {
        let q = qaly_gain_from_wait_reduction(5_000.0, 5.0, 0.80, 0.68);
        assert!((q - 57.7).abs() < 0.05);
    }

    /// Monetized at historical £20,000–£30,000/QALY ≈ £1.15M–£1.73M/year.
    #[test]
    fn health_value_is_1_15m_to_1_73m_per_year() {
        let q = qaly_gain_from_wait_reduction(5_000.0, 5.0, 0.80, 0.68);
        let low = monetized_value(q, 20_000.0);
        let high = monetized_value(q, 30_000.0);
        assert!((low - 1_150_000.0).abs() < 10_000.0);
        assert!((high - 1_730_000.0).abs() < 10_000.0);
    }

    /// Per-patient waiting cost over the 5-week wait matches the cohort math:
    /// (5/52) × 0.12 QALYs each.
    #[test]
    fn per_patient_waiting_cost_matches_cohort() {
        let per_patient = waiting_health_cost_qalys(5.0 / 52.0, 0.80, 0.68);
        let cohort = qaly_gain_from_wait_reduction(5_000.0, 5.0, 0.80, 0.68);
        assert!((per_patient * 5_000.0 - cohort).abs() < TOL);
    }

    /// Audit acceptance fixture (NHS England RTT Statistics User Guidance):
    /// 95/100 completed patients treated within 18w vs 60/100 incomplete
    /// pathways waiting within 18w → official performance is 60% and fails
    /// the 92% standard.
    #[test]
    fn official_incomplete_pathway_performance_detects_overdue_backlog() {
        let completed = rtt_performance_percent(95.0, 100.0).unwrap();
        assert!((completed - 95.0).abs() < TOL);

        let official = incomplete_pathway_performance_percent(60.0, 100.0).unwrap();
        assert!((official - 60.0).abs() < TOL);
        assert!(!meets_rtt_standard(official));
    }

    /// 4,600 of 5,000 incomplete pathways within 18 weeks is exactly the 92%
    /// operational standard boundary.
    #[test]
    fn ninety_two_percent_incomplete_pathways_meets_the_standard() {
        let p = incomplete_pathway_performance_percent(4_600.0, 5_000.0).unwrap();
        assert!((p - 92.0).abs() < TOL);
        assert!(meets_rtt_standard(p));
        assert!(!meets_rtt_standard(91.9));
    }

    /// RTT is the sum of stage durations, and the longest queue is the one
    /// to improve.
    #[test]
    fn pathway_sums_and_longest_stage() {
        let stages = [1.0, 6.0, 9.0, 2.0, 6.0];
        assert!((total_pathway_duration(&stages) - 24.0).abs() < TOL);
        assert!((longest_stage(&stages).unwrap() - 9.0).abs() < TOL);
    }

    // Edge cases: zero outstanding pathways or zero treated patients leave
    // the respective percentages undefined.
    #[test]
    fn zero_denominators_have_no_defined_performance() {
        assert!(incomplete_pathway_performance_percent(0.0, 0.0).is_none());
        assert!(rtt_performance_percent(0.0, 0.0).is_none());
    }

    // Edge case: an empty pathway has no longest stage.
    #[test]
    fn empty_pathway_has_no_longest_stage() {
        assert!(longest_stage(&[]).is_none());
    }
}
