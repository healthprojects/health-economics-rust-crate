//! # Willingness-to-Pay Thresholds
//!
//! A willingness-to-pay (WTP) threshold is the maximum a decision-maker will
//! pay per unit of health gain — the line λ that turns an ICER (incremental
//! cost-effectiveness ratio) into an adopt/reject decision.
//!
//! Run in reverse, the threshold is a value-based pricing model: the same
//! product carries a different maximum defensible price in every
//! jurisdiction's threshold regime. Two theories of what λ *is*: the
//! demand side (what society is willing to pay for health — a value
//! judgment) and the supply side (the health the budget currently produces
//! at the margin — an empirical quantity, Claxton's ~£13k/QALY for the NHS;
//! if the decision λ exceeds it, approving new tech displaces more health
//! than it adds).
//!
//! ## Formula
//!
//! ```text
//! Sign-safe adoption rule (for ΔE ≠ 0):
//!   Adopt if NMB = λ×ΔE − ΔC > 0
//!   Equivalently:
//!     for ΔE > 0: ICER = ΔC/ΔE < λ
//!     for ΔE < 0: ICER = ΔC/ΔE > λ  (savings per QALY lost must exceed λ)
//!
//! Maximum defensible price: price_max = λ × ΔE + offsets
//!
//! where:
//!   ΔC      — incremental cost vs. the comparator (£)
//!   ΔE      — incremental effect (health gain, e.g. QALYs)
//!   λ       — willingness-to-pay threshold (£ per QALY)
//!   NMB     — net monetary benefit (£)
//!   offsets — cost offsets the product generates elsewhere (£)
//! ```
//!
//! ## Why it matters
//!
//! The threshold is where health economics stops being measurement and
//! becomes policy. Every national system has one, explicit or implicit, and
//! knowing the local number tells you exactly how to price a health-value
//! claim. Dated programme benchmarks:
//! - **NICE (England) Technology Appraisals (TA):** historically
//!   £20,000–£30,000 per QALY (pre-April 2026, with an empirical average
//!   decision threshold of ≈ £24,400 across 2022–2024); from April 2026
//!   NICE's Health Technology Evaluations manual (PMG36, sections
//!   6.3.4–6.3.9) updated the standard range to **£25,000–£35,000 per QALY**
//!   for relevant technology appraisals, applied with independent appraisal
//!   committee judgment regarding uncertainty rather than as an automated
//!   pass/fail cutoff. NICE's 2022 severity modifiers scale QALY gains by
//!   ×1.2 or ×1.7, and NICE's separate **Highly Specialised Technologies
//!   (HST)** programme uses a distinct framework up to £100,000+/QALY.
//! - **ICER (US, non-governmental, 2023 framework):** $100,000–$150,000 per
//!   QALY/evLYG health-benefit price benchmarks.
//! - **Canada (CADTH / CDA-AMC):** ≈ CAD$50,000 per QALY reference figure.
//! - **WHO-CHOICE:** historically 1–3× GDP per capita per DALY averted (now
//!   discouraged as too blunt).
//! - **UK NHS supply side (Claxton et al., 2015):** ≈ £13,000 per QALY
//!   empirically displaced at the NHS margin.
//!
//! ## Example
//!
//! A digital therapeutic delivers 0.05 QALYs per treated patient at a net
//! cost (price minus offsets) of £800. The worked example below uses an
//! illustrative historical pre-April 2026 NICE Technology Appraisal
//! screening threshold of £20,000/QALY alongside two other market regimes:
//!
//! ```rust
//! use health_economics::willingness_to_pay_thresholds::{
//!     icer, adopt_by_icer, adopt_by_nmb, net_monetary_benefit,
//!     max_defensible_price,
//! };
//!
//! // ICER = 800 / 0.05 = £16,000 per QALY
//! let r = icer(800.0, 0.05).unwrap();
//! assert_eq!(r, 16_000.0);
//!
//! // Illustrative pre-April 2026 £20k screening threshold → passes (both forms agree).
//! assert_eq!(adopt_by_icer(800.0, 0.05, 20_000.0), Some(true));
//! assert!(adopt_by_nmb(20_000.0, 0.05, 800.0));
//! assert_eq!(net_monetary_benefit(20_000.0, 0.05, 800.0), 200.0);
//!
//! // Negative-effect interventions are decided accurately (no sign-flip bug):
//! // costing £100 more and losing 1 QALY is rejected; saving £30k for 1 QALY lost passes at £20k.
//! assert_eq!(adopt_by_icer(100.0, -1.0, 20_000.0), Some(false));
//! assert_eq!(adopt_by_icer(-30_000.0, -1.0, 20_000.0), Some(true));
//!
//! // Maximum defensible price at λ = £20,000: 0.05 × 20,000 = £1,000 + offsets.
//! assert_eq!(max_defensible_price(20_000.0, 0.05, 0.0), 1_000.0);
//! // US commercial framing at $150k/QALY: value-based price is far higher.
//! assert_eq!(max_defensible_price(150_000.0, 0.05, 0.0), 7_500.0);
//! // A GDP-per-capita country threshold of $4,000: under ~$200 net.
//! assert_eq!(max_defensible_price(4_000.0, 0.05, 0.0), 200.0);
//! ```
//!
//! Same product, three markets, three prices — the threshold *is* the
//! pricing model.
//!
//! ## Software engineering connection
//!
//! - Every engineering org has an implicit λ: the hurdle at which it funds
//!   tooling per engineer-hour saved.
//! - Making it explicit — "we fund anything under £40 per credible
//!   engineer-hour saved" — enables league-table comparison of platform
//!   investments, exactly as cost-per-QALY league tables rank health
//!   spending.
//! - The supply-side lesson transfers too: your true internal λ is what your
//!   *current* backlog produces at the margin, not what leadership says time
//!   is worth.
//!
//! ## Pitfalls
//!
//! - **Threshold shopping** across jurisdictions or citing the HST ceiling
//!   for an ordinary Technology Appraisal product.
//! - **Treating λ as a price floor or an automated decision rule**: clearing
//!   a threshold is an illustrative screening check, not a substitute for
//!   appraisal committee judgment or budget impact analysis.
//! - **Comparing raw negative ICERs to λ without checking the sign of ΔE**:
//!   dividing by a negative effect reverses the inequality; always use NMB
//!   or sign-aware rules like [`adopt_by_icer`].
//! - **Ignoring that thresholds move**: NICE's severity modifiers (2022) and
//!   April 2026 PMG36 threshold update (£25k–£35k) change effective λ;
//!   always date your policy claims and name the programme.
//!
//! ## Sources
//!
//! - NICE health technology evaluations: the manual (PMG36), sections
//!   6.3.4–6.3.9 (April 2026 threshold range £25k–£35k).
//!   <https://www.nice.org.uk/process/pmg36>
//! - NICE: changes to cost-effectiveness thresholds.
//!   <https://www.nice.org.uk/news/articles/changes-to-nice-s-cost-effectiveness-thresholds-confirmed>
//! - Empirical NICE threshold analysis, Value in Health 2024.
//!   <https://www.sciencedirect.com/science/article/pii/S1098301524000858>
//! - Claxton K, et al. HTA 2015;19(14).
//!   <https://www.journalslibrary.nihr.ac.uk/hta/hta19140/>
//! - ICER 2023 Value Assessment Framework.
//!   <https://icer.org/wp-content/uploads/2023/09/ICER_2023_VAF_For-Publication_092523.pdf>
//!
//! Topic doc: health-economics-metrics/topics/willingness-to-pay-thresholds.md

/// Incremental cost-effectiveness ratio: ΔC / ΔE.
///
/// The price of one unit of health gain (e.g. £ per QALY) bought by
/// switching from the comparator to the intervention.
///
/// # Arguments
///
/// * `incremental_cost` — ΔC, extra cost vs. the comparator (£).
/// * `incremental_effect` — ΔE, extra health gain (e.g. QALYs).
///
/// # Returns
///
/// `Some(icer)` in £ per effect unit; `None` when `incremental_effect` is
/// zero (the ratio is undefined — no ICER exists).
///
/// # Examples
///
/// ```rust
/// use health_economics::willingness_to_pay_thresholds::icer;
///
/// // £800 net cost for 0.05 QALYs → ICER = £16,000 per QALY.
/// let r = icer(800.0, 0.05).unwrap();
/// assert_eq!(r, 16_000.0);
///
/// // Zero incremental effect: no ICER.
/// assert!(icer(800.0, 0.0).is_none());
/// ```
#[must_use]
pub fn icer(incremental_cost: f64, incremental_effect: f64) -> Option<f64> {
    if incremental_effect == 0.0 {
        None
    } else {
        Some(incremental_cost / incremental_effect)
    }
}

/// Net monetary benefit at threshold λ: NMB = λ × ΔE − ΔC.
///
/// Converts the health gain into money at the threshold and subtracts the
/// incremental cost; positive NMB means the intervention is worth adopting
/// at that λ.
///
/// # Arguments
///
/// * `threshold` — λ, willingness-to-pay per effect unit (£/QALY).
/// * `incremental_effect` — ΔE, extra health gain (e.g. QALYs).
/// * `incremental_cost` — ΔC, extra cost vs. the comparator (£).
///
/// # Returns
///
/// Net monetary benefit (£); positive means adopt at this threshold.
///
/// # Examples
///
/// ```rust
/// use health_economics::willingness_to_pay_thresholds::net_monetary_benefit;
///
/// // NMB = 20,000 × 0.05 − 800 = £200 > 0 → passes illustrative £20k screen.
/// let nmb = net_monetary_benefit(20_000.0, 0.05, 800.0);
/// assert_eq!(nmb, 200.0);
/// ```
#[must_use]
pub fn net_monetary_benefit(threshold: f64, incremental_effect: f64, incremental_cost: f64) -> f64 {
    threshold * incremental_effect - incremental_cost
}

/// Sign-safe adoption decision on the ICER domain (ΔE ≠ 0).
///
/// Returns `None` when `incremental_effect == 0.0` (where no ICER exists;
/// use [`adopt_by_nmb`] instead). For any nonzero `incremental_effect`,
/// decides adoption via strictly positive net monetary benefit
/// (`threshold × incremental_effect − incremental_cost > 0.0`), which is
/// equivalent to `ICER < λ` when ΔE > 0 and `ICER > λ` when ΔE < 0
/// (disinvestment: cost savings per QALY lost must strictly exceed λ).
/// At exact indifference (`NMB == 0.0`), returns `Some(false)`.
///
/// # Migration note
///
/// Versions prior to this fix compared raw `ΔC / ΔE < λ` regardless of the
/// sign of `incremental_effect`, which inverted decisions whenever
/// `incremental_effect < 0.0` (recommending costlier, less-effective
/// interventions and rejecting high-saving disinvestments). Any caller
/// passing negative `incremental_effect` will now receive the sign-correct
/// decision matching [`adopt_by_nmb`].
///
/// # Arguments
///
/// * `incremental_cost` — ΔC, extra cost vs. the comparator (£).
/// * `incremental_effect` — ΔE, extra health gain (e.g. QALYs).
/// * `threshold` — λ, willingness-to-pay per effect unit (£/QALY).
///
/// # Returns
///
/// `Some(true)` to adopt, `Some(false)` to reject; `None` when
/// `incremental_effect` is zero (no ICER exists — use [`adopt_by_nmb`],
/// which is defined even at ΔE = 0).
///
/// # Examples
///
/// ```rust
/// use health_economics::willingness_to_pay_thresholds::adopt_by_icer;
///
/// // £16,000/QALY is below an illustrative £20,000 threshold → adopt.
/// assert_eq!(adopt_by_icer(800.0, 0.05, 20_000.0), Some(true));
///
/// // Above a $4,000 GDP-per-capita threshold → reject.
/// assert_eq!(adopt_by_icer(800.0, 0.05, 4_000.0), Some(false));
///
/// // Costs more and loses health (dominated) → reject.
/// assert_eq!(adopt_by_icer(100.0, -1.0, 20_000.0), Some(false));
///
/// // Saves £30,000 for 1 QALY lost at λ = £20,000 (NMB = +£10,000) → adopt.
/// assert_eq!(adopt_by_icer(-30_000.0, -1.0, 20_000.0), Some(true));
///
/// // Zero incremental effect: the ICER rule is undefined.
/// assert_eq!(adopt_by_icer(800.0, 0.0, 20_000.0), None);
/// ```
#[must_use]
pub fn adopt_by_icer(
    incremental_cost: f64,
    incremental_effect: f64,
    threshold: f64,
) -> Option<bool> {
    if incremental_effect == 0.0 {
        None
    } else {
        Some(adopt_by_nmb(
            threshold,
            incremental_effect,
            incremental_cost,
        ))
    }
}

/// Decision rule on the NMB form: adopt if λ × ΔE − ΔC > 0.
///
/// Equivalent to [`adopt_by_icer`] for every nonzero ΔE (both positive and
/// negative), and defined even when ΔE = 0, since it never divides.
///
/// # Arguments
///
/// * `threshold` — λ, willingness-to-pay per effect unit (£/QALY).
/// * `incremental_effect` — ΔE, extra health gain (e.g. QALYs).
/// * `incremental_cost` — ΔC, extra cost vs. the comparator (£).
///
/// # Returns
///
/// `true` when the net monetary benefit is strictly positive.
///
/// # Examples
///
/// ```rust
/// use health_economics::willingness_to_pay_thresholds::adopt_by_nmb;
///
/// // NMB = 20,000 × 0.05 − 800 = £200 > 0 → adopt.
/// assert!(adopt_by_nmb(20_000.0, 0.05, 800.0));
///
/// // With no health gain, a costly product is never adopted.
/// assert!(!adopt_by_nmb(20_000.0, 0.0, 800.0));
/// ```
#[must_use]
pub fn adopt_by_nmb(threshold: f64, incremental_effect: f64, incremental_cost: f64) -> bool {
    net_monetary_benefit(threshold, incremental_effect, incremental_cost) > 0.0
}

/// Maximum defensible price: value-based pricing run in reverse from λ.
///
/// The most a jurisdiction with threshold λ can be asked to pay is the
/// health gain valued at the threshold, plus any cost offsets the product
/// generates elsewhere: `price_max` = λ × ΔE + offsets. Same product, three
/// markets, three prices — the threshold *is* the pricing model.
///
/// # Arguments
///
/// * `threshold` — λ, willingness-to-pay per QALY in the target market
///   (£ or $ per QALY).
/// * `qalys_gained` — ΔE, QALYs gained per treated patient.
/// * `cost_offsets` — costs the product avoids elsewhere in the system, per
///   patient (same currency).
///
/// # Returns
///
/// Maximum defensible price per treated patient (same currency as
/// `threshold`).
///
/// # Examples
///
/// ```rust
/// use health_economics::willingness_to_pay_thresholds::max_defensible_price;
///
/// // Illustrative pre-April 2026 NICE λ = £20,000: price_max = £1,000 + offsets.
/// assert_eq!(max_defensible_price(20_000.0, 0.05, 0.0), 1_000.0);
/// assert_eq!(max_defensible_price(20_000.0, 0.05, 300.0), 1_300.0);
///
/// // US commercial framing at $150k/QALY: $7,500 for the same 0.05 QALYs.
/// assert_eq!(max_defensible_price(150_000.0, 0.05, 0.0), 7_500.0);
/// ```
#[must_use]
pub fn max_defensible_price(threshold: f64, qalys_gained: f64, cost_offsets: f64) -> f64 {
    threshold * qalys_gained + cost_offsets
}

#[cfg(test)]
mod tests {
    use super::*;

    // Worked example: "ICER = 800 / 0.05 = £16,000 per QALY".
    /// ICER = 800 / 0.05 = £16,000 per QALY.
    #[test]
    fn icer_is_16_000_per_qaly() {
        let r = icer(800.0, 0.05).unwrap();
        assert!((r - 16_000.0).abs() < 1e-9);
    }

    // Worked example: illustrative pre-April 2026 £20k screening threshold —
    // checked through both equivalent rule forms.
    /// £16,000 is below an illustrative £20,000 threshold, so passes by both
    /// the ICER rule and the equivalent NMB rule.
    #[test]
    fn fundable_in_england_below_20k_threshold() {
        assert_eq!(adopt_by_icer(800.0, 0.05, 20_000.0), Some(true));
        assert!(adopt_by_nmb(20_000.0, 0.05, 800.0));
        // NMB = 20,000 × 0.05 − 800 = £200 > 0
        let nmb = net_monetary_benefit(20_000.0, 0.05, 800.0);
        assert!((nmb - 200.0).abs() < 1e-9);
    }

    // Worked example: "at λ = £20,000, price_max = 0.05 × 20,000 + offsets
    // = £1,000 + offsets".
    /// At λ = £20,000, `price_max` = 0.05 × 20,000 + offsets = £1,000 + offsets.
    #[test]
    fn max_price_in_england_is_1_000_plus_offsets() {
        let price = max_defensible_price(20_000.0, 0.05, 0.0);
        assert!((price - 1_000.0).abs() < 1e-9);
        let price_with_offsets = max_defensible_price(20_000.0, 0.05, 300.0);
        assert!((price_with_offsets - 1_300.0).abs() < 1e-9);
    }

    // Worked example: "A GDP-per-capita country threshold of $4,000: the
    // same product must cost under ~$200 net".
    /// A GDP-per-capita country threshold of $4,000: the same product must
    /// cost under ~$200 net.
    #[test]
    fn max_price_at_4_000_threshold_is_200() {
        let price = max_defensible_price(4_000.0, 0.05, 0.0);
        assert!((price - 200.0).abs() < 1e-9);
    }

    // Worked example: "US commercial framing at $150k/QALY: value-based
    // price is far higher".
    /// US commercial framing at $150k/QALY: value-based price is far higher
    /// ($7,500 for the same 0.05 QALYs).
    #[test]
    fn us_framing_at_150k_gives_far_higher_price() {
        let price = max_defensible_price(150_000.0, 0.05, 0.0);
        assert!((price - 7_500.0).abs() < 1e-9);
    }

    // Edge-case contract: ΔE = 0 means the ratio ΔC/ΔE — and hence the
    // ICER decision rule — is undefined across every sign of ΔC.
    /// Zero incremental effect: no ICER, and the ICER decision rule is None.
    #[test]
    fn zero_effect_has_no_icer() {
        for dc in [-100.0, 0.0, 800.0] {
            assert!(icer(dc, 0.0).is_none());
            assert!(adopt_by_icer(dc, 0.0, 20_000.0).is_none());
        }
        // NMB remains defined on the zero-effect axis: cheaper adopts, equal/costlier rejects.
        assert!(adopt_by_nmb(20_000.0, 0.0, -100.0));
        assert!(!adopt_by_nmb(20_000.0, 0.0, 0.0));
        assert!(!adopt_by_nmb(20_000.0, 0.0, 800.0));
    }

    /// All four quadrants, zero-cost axis, and exact indifference at λ = £20,000.
    #[test]
    fn adopt_by_icer_covers_all_four_quadrants_axes_and_indifference() {
        let wtp = 20_000.0;

        // Audit acceptance witnesses for negative incremental effect:
        // +£100 cost and -1 QALY → NMB = -£20,100 → reject.
        assert_eq!(adopt_by_icer(100.0, -1.0, wtp), Some(false));
        assert!(!adopt_by_nmb(wtp, -1.0, 100.0));
        // -£30,000 cost and -1 QALY → NMB = +£10,000 → adopt.
        assert_eq!(adopt_by_icer(-30_000.0, -1.0, wtp), Some(true));
        assert!(adopt_by_nmb(wtp, -1.0, -30_000.0));

        // SW quadrant below threshold savings: -£10,000 for -1 QALY → NMB = -£10,000 → reject.
        assert_eq!(adopt_by_icer(-10_000.0, -1.0, wtp), Some(false));

        // NE quadrant: below vs above threshold.
        assert_eq!(adopt_by_icer(15_000.0, 1.0, wtp), Some(true));
        assert_eq!(adopt_by_icer(25_000.0, 1.0, wtp), Some(false));

        // SE quadrant (dominant): cheaper and better → adopt.
        assert_eq!(adopt_by_icer(-5_000.0, 1.0, wtp), Some(true));

        // Zero-cost axis (ΔC = 0): free gain adopts; equal-cost loss rejects.
        assert_eq!(adopt_by_icer(0.0, 1.0, wtp), Some(true));
        assert_eq!(adopt_by_icer(0.0, -1.0, wtp), Some(false));

        // Exact indifference (NMB == 0) in both NE and SW quadrants → strict adoption is false.
        assert_eq!(adopt_by_icer(20_000.0, 1.0, wtp), Some(false));
        assert!(!adopt_by_nmb(wtp, 1.0, 20_000.0));
        assert_eq!(adopt_by_icer(-20_000.0, -1.0, wtp), Some(false));
        assert!(!adopt_by_nmb(wtp, -1.0, -20_000.0));
    }
}
