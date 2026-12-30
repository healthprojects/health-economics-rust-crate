//! # Exact-Cents Cost Allocation
//!
//! Splitting a total amount of money — a shared grant, an infrastructure
//! bill, a budget-impact total — across several recipients by naive
//! percentage arithmetic routinely produces parts that don't sum back to
//! the original total. This is the "Money" bug class from Martin Fowler's
//! *Patterns of Enterprise Application Architecture* (2002): rounding each
//! recipient's share independently loses (or gains) cents, and the error
//! surfaces only when someone reconciles the parts against the whole.
//!
//! The fix is the **largest remainder method** (Hamilton method): give each
//! recipient the whole number of minor units (cents) their share entitles
//! them to, then distribute whatever minor units are left over — one each —
//! to the recipients with the largest fractional remainder, breaking exact
//! ties deterministically by earliest recipient index, so the parts always
//! sum to *exactly* the original total.
//!
//! ## Formula
//!
//! ```text
//! Naive (broken) method:
//!   part_i = round(total * share_i / sum(shares))   -- rounds each part alone
//!
//! Exact method (largest remainder over integer minor units):
//!   1. total_minor = exact_minor_units(total, currency.exponent)
//!                    (rejects fractional sub-minor-unit inputs)
//!   2. base_i      = floor(|total_minor| * share_i / sum(shares))
//!      rem_i       = (|total_minor| * share_i) mod sum(shares)
//!   3. leftover    = |total_minor| - sum(base_i)
//!   4. give one extra minor unit each to the `leftover` recipients with
//!      the largest `rem_i` (ties broken by lowest index in `shares`)
//!   5. restore the sign of `total` (refunds allocate symmetrically)
//!
//! Guarantee: sum(part_i) == total, always, for every Ok(parts).
//! ```
//!
//! ## Why it matters
//!
//! This is a named, foundational pattern in enterprise software
//! engineering, not a one-off trick — real financial-reconciliation
//! failures have shipped from exactly this class of `f64`-percentage
//! rounding bug. It is also directly relevant to this crate's
//! [`crate::budget_impact_analysis`] and [`crate::total_cost_of_ownership`]
//! modules, both of which currently sum plain `f64` costs: whenever a
//! budget-impact total or a TCO figure has to be split across sites,
//! cohorts, or financial years, the split must reconcile exactly back to
//! the published total, or the whole model loses the finance director's
//! trust.
//!
//! ## Example
//!
//! Split $100.00 three equal ways. Naively, $100.00 ÷ 3 = $33.333…, and
//! rounding each part independently to the nearest cent ($33.33, $33.33,
//! $33.33) sums to only $99.99 — one cent short. `allocate_by_shares`
//! allocates exact minor units by largest remainder (earliest index breaks
//! ties), so three equal shares give `[$33.34, $33.33, $33.33]` and sum to
//! exactly $100.00, while splitting $0.01 across shares `[1, 9]` gives the
//! cent to the recipient with the larger remainder (`[$0.00, $0.01]`):
//!
//! ```rust
//! use health_economics::exact_cents_cost_allocation::allocate_by_shares;
//! use rusty_money::{iso, Money};
//!
//! let total = Money::from_major(100, iso::USD);
//! let parts = allocate_by_shares(total, &[1, 1, 1]).unwrap();
//! assert_eq!(
//!     parts,
//!     vec![
//!         Money::from_minor(3_334, iso::USD),
//!         Money::from_minor(3_333, iso::USD),
//!         Money::from_minor(3_333, iso::USD),
//!     ]
//! );
//! let sum = parts[0].add(parts[1]).unwrap().add(parts[2]).unwrap();
//! assert_eq!(sum, total);
//!
//! // Splitting one cent with shares [1, 9] awards it to the larger remainder.
//! let one_cent = Money::from_minor(1, iso::USD);
//! let weighted = allocate_by_shares(one_cent, &[1, 9]).unwrap();
//! assert_eq!(
//!     weighted,
//!     vec![Money::from_minor(0, iso::USD), Money::from_minor(1, iso::USD)]
//! );
//! ```
//!
//! ## Software engineering connection
//!
//! This is literally "the `Money` pattern" — a foundational, named pattern
//! in enterprise software engineering for exactly this bug class. It ties
//! directly into this crate's existing [`crate::budget_impact_analysis`]
//! and [`crate::total_cost_of_ownership`] modules, both of which currently
//! sum plain `f64` costs: whenever one of those totals must be split
//! across recipients rather than merely summed, this is the correct
//! primitive to reach for instead of a hand-rolled percentage split.
//!
//! ## Pitfalls
//!
//! - **Percentage-then-round instead of largest-remainder**: allocating
//!   with `f64` percentages and rounding each recipient independently,
//!   which compounds rounding error and rarely sums back to the total,
//!   especially across many recipients.
//! - **Allocating an unrounded intermediate `Money`**: functions such as
//!   [`crate::currency_safe_cost_rollup::apply_multiplier`] can produce
//!   sub-minor-unit amounts (e.g. `$0.019`). Call `Money::round` with an
//!   explicit rounding convention before calling [`allocate_by_shares`],
//!   which rejects fractional minor units rather than silently dropping them.
//! - **Ignoring currency minor-unit exponents**: assuming every currency
//!   has 2 decimal places — Japanese Yen has 0 and Bahraini Dinar has 3 —
//!   this implementation reads the ISO 4217 minor-unit exponent directly
//!   from the currency.
//! - **Re-running an allocation on an already-allocated remainder**
//!   without idempotency checks, which can double-credit the same cent to
//!   the same recipient.
//!
//! ## Sources
//!
//! - Fowler M. "Patterns of Enterprise Application Architecture."
//!   Addison-Wesley, 2002 — the `Money` and `Allocate` patterns.
//! - ISO 4217 — currency and funds code standard, which defines each
//!   currency's minor-unit exponent.
//!
//! Topic doc: health-economics-metrics/topics/exact-cents-cost-allocation.md

use rust_decimal::Decimal;
use rusty_money::{Money, MoneyError, iso};

/// Splits `total` across `shares` using the exact largest-remainder method
/// so the parts always sum to exactly `total`.
///
/// Each recipient first receives `floor(|total_minor| × share / sum(shares))`
/// minor units (using the currency's ISO 4217 exponent), then any leftover
/// minor units are distributed one at a time to the recipients with the
/// largest fractional remainder. Exact remainder ties are broken
/// deterministically in favor of the earliest recipient index in `shares`.
/// Zero-share recipients always receive zero minor units. Negative amounts
/// (refunds) allocate symmetrically by magnitude and preserve the negative
/// sign.
///
/// # Arguments
///
/// * `total` — the amount to split; must represent an exact whole number of
///   the currency's minor units (no sub-cent residue).
/// * `shares` — the relative share of each recipient (e.g. `&[1, 1, 1]`
///   for three equal shares, or `&[40, 35, 25]` for a 40/35/25 split).
///   Must be non-empty with at least one positive share.
///
/// # Errors
///
/// * Returns [`MoneyError::InvalidAmount`] if `shares` is empty, if the sum
///   of `shares` is zero, or if `total` contains fractional sub-minor units
///   (e.g. USD `$0.019` — round explicitly with [`Money::round`] first so
///   the rounding policy is explicit and reconciliation holds).
/// * Returns [`MoneyError::Overflow`] if scaling `total` to integer minor
///   units overflows [`Decimal`].
///
/// # Examples
///
/// ```rust
/// use health_economics::exact_cents_cost_allocation::allocate_by_shares;
/// use rusty_money::{iso, Money};
///
/// let total = Money::from_major(100, iso::USD);
/// let parts = allocate_by_shares(total, &[1, 1, 1]).unwrap();
/// assert_eq!(
///     parts,
///     vec![
///         Money::from_minor(3_334, iso::USD),
///         Money::from_minor(3_333, iso::USD),
///         Money::from_minor(3_333, iso::USD),
///     ]
/// );
/// let sum = parts[0].add(parts[1]).unwrap().add(parts[2]).unwrap();
/// assert_eq!(sum, total);
/// ```
pub fn allocate_by_shares(
    total: Money<'static, iso::Currency>,
    shares: &[u32],
) -> Result<Vec<Money<'static, iso::Currency>>, MoneyError> {
    let total_shares: u128 = shares.iter().map(|&s| u128::from(s)).sum();
    if total_shares == 0 {
        return Err(MoneyError::InvalidAmount);
    }

    let currency = total.currency();
    let exponent = currency.exponent;
    let scale_factor = Decimal::from(10_u64.pow(exponent));
    let scaled = total
        .amount()
        .checked_mul(scale_factor)
        .ok_or(MoneyError::Overflow)?
        .normalize();
    if scaled.scale() != 0 {
        return Err(MoneyError::InvalidAmount);
    }

    let total_minor = scaled.mantissa();
    let abs_minor = total_minor.unsigned_abs();

    let mut units = Vec::with_capacity(shares.len());
    let mut remainders = Vec::with_capacity(shares.len());
    let mut allocated: u128 = 0;

    for &share in shares {
        // `abs_minor < 2^96` (Decimal mantissa limit) and `share < 2^32`,
        // so their product is strictly below `2^128` and cannot overflow.
        let numerator = abs_minor * u128::from(share);
        let base = numerator / total_shares;
        let remainder = numerator % total_shares;
        units.push(base);
        remainders.push(remainder);
        allocated += base;
    }

    // `abs_minor - allocated < shares.len()`, so the leftover count fits in `usize`.
    #[allow(clippy::cast_possible_truncation)]
    let leftover = (abs_minor - allocated) as usize;
    let mut order: Vec<usize> = (0..shares.len()).collect();
    // Largest fractional remainder first; ties broken by earliest recipient index.
    order.sort_by(|&a, &b| remainders[b].cmp(&remainders[a]).then_with(|| a.cmp(&b)));
    for &idx in &order[..leftover] {
        units[idx] += 1;
    }

    let is_negative = total_minor < 0;
    let parts = units
        .into_iter()
        .map(|u| {
            // `u <= abs_minor < 2^96`, well within `i128`'s signed range.
            #[allow(clippy::cast_possible_wrap)]
            let signed = if is_negative { -(u as i128) } else { u as i128 };
            Money::from_decimal(Decimal::from_i128_with_scale(signed, exponent), currency)
        })
        .collect();
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum_parts(parts: &[Money<'static, iso::Currency>]) -> Money<'static, iso::Currency> {
        parts[1..]
            .iter()
            .fold(parts[0], |acc, &p| acc.add(p).unwrap())
    }

    /// Worked example: $100.00 split three equal ways gives [$33.34, $33.33,
    /// $33.33] (deterministic earliest-index tie-break) and sums to $100.00.
    #[test]
    fn splits_100_usd_three_ways_with_deterministic_tie_break() {
        let total = Money::from_major(100, iso::USD);
        let parts = allocate_by_shares(total, &[1, 1, 1]).unwrap();

        assert_eq!(
            parts,
            vec![
                Money::from_minor(3_334, iso::USD),
                Money::from_minor(3_333, iso::USD),
                Money::from_minor(3_333, iso::USD),
            ]
        );
        assert_eq!(sum_parts(&parts), total);
    }

    /// Audit witness: splitting 1 US cent across [1, 9] awards it to the
    /// larger fractional remainder (0.9 > 0.1), giving [$0.00, $0.01].
    /// Reversing the shares to [9, 1] gives [$0.01, $0.00].
    #[test]
    fn one_cent_goes_to_largest_remainder_in_either_order() {
        let one_cent = Money::from_minor(1, iso::USD);

        let forward = allocate_by_shares(one_cent, &[1, 9]).unwrap();
        assert_eq!(
            forward,
            vec![
                Money::from_minor(0, iso::USD),
                Money::from_minor(1, iso::USD)
            ]
        );
        assert_eq!(sum_parts(&forward), one_cent);

        let reversed = allocate_by_shares(one_cent, &[9, 1]).unwrap();
        assert_eq!(
            reversed,
            vec![
                Money::from_minor(1, iso::USD),
                Money::from_minor(0, iso::USD)
            ]
        );
        assert_eq!(sum_parts(&reversed), one_cent);
    }

    /// Uneven shares (40/35/25) and zero shares mixed with positive shares
    /// allocate exact recipient amounts and reconcile to the total.
    #[test]
    fn uneven_and_zero_shares_allocate_and_reconcile() {
        let total = Money::from_major(100, iso::USD);
        let parts = allocate_by_shares(total, &[40, 35, 25]).unwrap();
        assert_eq!(
            parts,
            vec![
                Money::from_major(40, iso::USD),
                Money::from_major(35, iso::USD),
                Money::from_major(25, iso::USD),
            ]
        );
        assert_eq!(sum_parts(&parts), total);

        let dollar = Money::from_minor(100, iso::USD);
        let with_zeros = allocate_by_shares(dollar, &[0, 1, 0, 2]).unwrap();
        assert_eq!(
            with_zeros,
            vec![
                Money::from_minor(0, iso::USD),
                Money::from_minor(33, iso::USD),
                Money::from_minor(0, iso::USD),
                Money::from_minor(67, iso::USD),
            ]
        );
        assert_eq!(sum_parts(&with_zeros), dollar);
    }

    /// Refunds (negative amounts) allocate symmetrically by largest remainder
    /// and sum back to the exact negative total.
    #[test]
    fn negative_refund_allocates_symmetrically() {
        let refund = Money::from_minor(-1, iso::USD);
        let parts = allocate_by_shares(refund, &[1, 9]).unwrap();
        assert_eq!(
            parts,
            vec![
                Money::from_minor(0, iso::USD),
                Money::from_minor(-1, iso::USD),
            ]
        );
        assert_eq!(sum_parts(&parts), refund);

        let refund_100 = Money::from_major(-100, iso::USD);
        let split = allocate_by_shares(refund_100, &[1, 1, 1]).unwrap();
        assert_eq!(
            split,
            vec![
                Money::from_minor(-3_334, iso::USD),
                Money::from_minor(-3_333, iso::USD),
                Money::from_minor(-3_333, iso::USD),
            ]
        );
        assert_eq!(sum_parts(&split), refund_100);
    }

    /// Currencies with 0 decimal places (JPY) and 3 decimal places (BHD, KWD)
    /// allocate in their exact ISO 4217 minor units.
    #[test]
    fn zero_and_three_decimal_currencies_reconcile_exactly() {
        // JPY (exponent 0): ¥100 split [1, 2] -> [¥33, ¥67].
        let yen = Money::from_major(100, iso::JPY);
        let jpy_parts = allocate_by_shares(yen, &[1, 2]).unwrap();
        assert_eq!(
            jpy_parts,
            vec![
                Money::from_major(33, iso::JPY),
                Money::from_major(67, iso::JPY)
            ]
        );
        assert_eq!(sum_parts(&jpy_parts), yen);

        // BHD (exponent 3): 1.000 BHD split [1, 2] -> [0.333 BHD, 0.667 BHD].
        let dinars = Money::from_minor(1_000, iso::BHD);
        let bhd_parts = allocate_by_shares(dinars, &[1, 2]).unwrap();
        assert_eq!(
            bhd_parts,
            vec![
                Money::from_minor(333, iso::BHD),
                Money::from_minor(667, iso::BHD),
            ]
        );
        assert_eq!(sum_parts(&bhd_parts), dinars);

        // KWD (exponent 3): 0.001 KWD split [1, 9] -> [0.000 KWD, 0.001 KWD].
        let one_kwd_minor = Money::from_minor(1, iso::KWD);
        let kwd_parts = allocate_by_shares(one_kwd_minor, &[1, 9]).unwrap();
        assert_eq!(
            kwd_parts,
            vec![
                Money::from_minor(0, iso::KWD),
                Money::from_minor(1, iso::KWD),
            ]
        );
        assert_eq!(sum_parts(&kwd_parts), one_kwd_minor);
    }

    /// Fractional sub-minor-unit inputs (e.g. USD $0.019), empty/all-zero
    /// shares, and Decimal overflow return documented `MoneyError` variants.
    #[test]
    fn rejects_sub_minor_units_invalid_shares_and_overflow() {
        let sub_cent_usd = Money::from_decimal(Decimal::new(19, 3), iso::USD);
        assert_eq!(
            allocate_by_shares(sub_cent_usd, &[1, 1]),
            Err(MoneyError::InvalidAmount)
        );

        let sub_minor_bhd = Money::from_decimal(Decimal::new(10_055, 4), iso::BHD);
        assert_eq!(
            allocate_by_shares(sub_minor_bhd, &[1, 1]),
            Err(MoneyError::InvalidAmount)
        );

        let valid = Money::from_major(10, iso::USD);
        assert_eq!(
            allocate_by_shares(valid, &[]),
            Err(MoneyError::InvalidAmount)
        );
        assert_eq!(
            allocate_by_shares(valid, &[0, 0]),
            Err(MoneyError::InvalidAmount)
        );

        let huge = Money::from_decimal(Decimal::MAX, iso::USD);
        assert_eq!(allocate_by_shares(huge, &[1, 1]), Err(MoneyError::Overflow));
    }
}
