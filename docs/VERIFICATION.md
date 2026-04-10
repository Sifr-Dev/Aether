# Verification

Run from a checkout:

```sh
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

On my machine (Ryzen 7 7435HS, Linux, Rust 1.100.0):

- `cargo build --workspace --locked` exits 0 with four manifest warnings about
  unused workspace dependencies and no errors.
- `cargo test --workspace --locked` reports **64 passed, 0 failed, 0 ignored**:
  crypto 27, sync 10, p2p 6, hash 5, store 5, capability 4, runtime 4,
  diststore 1, mesh 1, transport 1.
- `cargo test -p aether-crypto --features test-vectors` reports 27 unit tests,
  two ML-DSA checks (one official key-generation vector and one internal
  round-trip), and four ML-KEM vectors passed. The three official ML-DSA
  sign/verify checks stay ignored because the implementation does not match
  FIPS 204 yet.

The tests run with `--test-threads=1` because several crypto tests are
intentionally state-sensitive.

No benchmark suite exists, so this repository makes no performance claims.
