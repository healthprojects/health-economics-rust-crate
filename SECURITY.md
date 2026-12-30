# Security policy

## Supported versions

Security fixes are made on the latest released version. Users should upgrade
to that version before reporting a problem that may already be fixed.

## Reporting a vulnerability

Please use GitHub's private vulnerability reporting for this repository:

<https://github.com/healthprojects/health-economics-rust-crate/security/advisories/new>

Do not open a public issue for a suspected vulnerability. Include the affected
version, a minimal reproduction, impact, and any suggested mitigation. You can
expect acknowledgement within seven days. We will coordinate disclosure after
the issue is understood and a fix is available.

This crate contains pure calculation functions and no network, file-system,
authentication, or unsafe-code surface. Numerical correctness, denial of
service through pathological input, dependency vulnerabilities, and accidental
panics are still in scope for security reports.

## Cryptographic inventory

Following [`spec/post-quantum-cryptography/index.md`](spec/post-quantum-cryptography/index.md),
this repository maintains an explicit cryptographic inventory:

- **Runtime cryptographic surface:** none. `health-economics` is a pure
  calculation library with no TLS, HTTP, SSH, database, key-management,
  signing, encryption, or hashing primitives.
- **Runtime dependencies:** only `rusty-money` and `rust_decimal` (for
  exact-decimal currency arithmetic in three modules) plus their non-cryptographic
  transitive dependencies (`arrayvec`, `num-traits`).
- **Randomness:** `probabilistic_sensitivity_analysis::Lcg` is a seeded,
  deterministic, non-cryptographic linear congruential generator used solely
  for reproducible Monte Carlo simulations, never for security tokens or keys.
- **Automated drift prevention (Rule 11):** `deny.toml` explicitly bans `ring`,
  and `bin/check-spec-coverage` (executed by `bin/ci`) inspects the runtime
  dependency tree (`cargo tree --edges normal --prefix none`) on every CI run
  and fails if any unexpected cryptographic crate (`ring`, `rustls`, `openssl`,
  `openssl-sys`, `native-tls`, `ml-kem`, `ml-dsa`, `oqs`, `libcrux`) enters
  runtime dependencies.
- **No compliance claim (Rule 12):** Per Rule 12 of
  [`spec/post-quantum-cryptography/index.md`](spec/post-quantum-cryptography/index.md),
  this document makes no certification or compliance claim for downstream
  deployments. Any application embedding `health-economics` must separately
  inventory and verify its own TLS, storage, key-wrapping, and signing layers.
