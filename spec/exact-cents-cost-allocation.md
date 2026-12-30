# Spec: Exact-Cents Cost Allocation

- **Module**: [`src/exact_cents_cost_allocation.rs`](../src/exact_cents_cost_allocation.rs)
- **Status**: implemented
- **Upstream topic**: `health-economics-metrics/topics/exact-cents-cost-allocation.md`

See [`spec/README.md`](README.md) for what belongs in this file versus in
the module's rustdoc.

## Contract

### `allocate_by_shares(total: Money<'static, iso::Currency>, shares: &[u32]) -> Result<Vec<Money<'static, iso::Currency>>, MoneyError>`

- Formula (Hamilton / largest remainder method over exact integer minor
  units, preserving sign for negative/refund amounts):
  1. Convert `total` to exact minor units `total_minor = total.amount() × 10^exponent`
     using the currency's ISO 4217 minor-unit exponent (`0` for JPY, `2` for
     USD/GBP/EUR, `3` for BHD/KWD, etc.). Require `total_minor` to be an
     exact integer (no fractional sub-minor-unit residue).
  2. For each recipient `i`, compute exact magnitude quota
     `base_i = floor(|total_minor| × share_i / sum(shares))` and exact
     remainder numerator `rem_i = (|total_minor| × share_i) mod sum(shares)`.
  3. Distribute the `leftover = |total_minor| − sum(base_i)` remaining minor
     units — one minor unit each — to the recipients with the largest `rem_i`.
     Deterministic tie-breaking rule: when two recipients have identical
     fractional remainders (`rem_a == rem_b`), the recipient with the
     smaller index in `shares` receives the unit first. Zero-share
     recipients always have `rem_i == 0` and always receive zero.
  4. Apply the sign of `total` (so negative refunds satisfy
     `allocate_by_shares(-total, shares) == -allocate_by_shares(total, shares)`).
  Guarantee: `sum(parts) == total` exactly for every `Ok(parts)`.
- Returns `Err(MoneyError::InvalidAmount)` iff `shares` is empty,
  `sum(shares) == 0`, or `total` has a fractional minor-unit component (e.g.
  USD `0.019`, which is not an exact number of cents — callers must round
  explicitly with their chosen rounding rule before allocating).
- Returns `Err(MoneyError::Overflow)` iff scaling `total` into minor units
  overflows `Decimal`.
- Worked example: `allocate_by_shares(Money::from_major(100, iso::USD), &[1, 1, 1])`
  returns `Ok([Money($33.34), Money($33.33), Money($33.33)])` whose sum
  equals `Money::from_major(100, iso::USD)` exactly;
  `allocate_by_shares(Money::from_minor(1, iso::USD), &[1, 9])` returns
  `Ok([Money($0.00), Money($0.01)])`.

## Invariants

- Exact reconciliation: for every `Ok(parts)`, summing `parts` equals `total`
  exactly, across currencies with 0, 2, or 3 decimal places and for both
  positive and negative (refund) amounts.
- Largest remainder monotonicity: with equal base quotas, a recipient with a
  strictly larger fractional remainder always receives a leftover minor unit
  before one with a smaller remainder (e.g. 1 cent across `[1, 9]` yields
  `[$0.00, $0.01]`, and across `[9, 1]` yields `[$0.01, $0.00]`).
- Zero-share recipients always receive zero minor units.
- Sub-minor-unit inputs (e.g. USD `$0.019` from an unrounded
  `apply_multiplier`) are rejected with `Err(MoneyError::InvalidAmount)`
  rather than silently truncated.
