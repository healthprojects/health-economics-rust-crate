**I recommend fixing six calculation and reporting paths before relying on them in production.** The [production readiness audit and coding backlog](/Users/jph/git/publicprojects-io/health-economics-rust-crate/docs/audits/production-readiness-2026-11-25.md) contains 13 prioritized work items with evidence, affected files, and acceptance criteria.

| Priority | Finding | Production consequence |
|---|---|---|
| P1 | The ICER adoption rule reverses decisions for negative health effects. | It recommends an intervention that costs £100 more and loses one QALY at a £20,000 threshold. |
| P1 | Markov discounting applies a full year’s rate to every cycle. | Two half-year cycles yield £182.64 where the documented annual rate implies £190.91. |
| P1 | Exact-money allocation assigns residual cents in input order. | A 10%/90% split gives the only cent to the 10% recipient. Sub-cent inputs can also lose value silently. |
| P1 | Referral-to-treatment reporting uses completed treatments as its denominator. | A service can appear to meet the 92% standard while most patients still waiting are overdue. [NHS England definition](https://www.england.nhs.uk/statistics/statistical-work-areas/rtt-waiting-times/rtt-statistics-user-guidance/) |
| P1 | Duplicate alternatives can hide extended dominance. | The efficiency frontier retains an option costing 100 when a mix of alternatives delivers the same effect for 60. |
| P1 | The sample-information estimator overstates the applicability of its formula. | In a simple conjugate-normal case, it values a study at 50% of perfect information when the independently derived value is 70.71%. That difference can reverse a funding decision. |

**The existing checks are worth keeping.** At commit `9c4147a`, all 1,720 unit, integration, and documentation tests passed. Measured line, function, and region coverage reached 100%. Minimum-supported-Rust tests, WASM compilation, and testing of the unpacked crate also passed. The findings show where a spec and its tests share the same mistaken assumption.

**Start with adoption, discounting, and allocation.** Each has a small public-API regression case and an independently checkable answer. The backlog also covers diagnostic ranking, numerical stability, payer guidance, agent-facing signatures, release packaging, and CI permissions.

The audit is the sole deliverable. Its verification covers the local checkout and selected domain methods. Hosted CI, a fresh full mutation run, and independent scientific validation of every metric remain unverified.