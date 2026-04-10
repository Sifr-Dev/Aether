**English** | [العربية](README.ar.md)

# Aether

An early prototype of a peer-to-peer operating system in `no_std` Rust, with its
own post-quantum cryptography, capability security, content-addressed storage,
CRDTs and a UDP transport. No external crates.

<p>
  <a href="https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Rust stable" src="https://img.shields.io/badge/RUST-STABLE-dea584?logo=rust&logoColor=white">
  <img alt="Tests: 64 passing" src="https://img.shields.io/badge/TESTS-64_PASSING-39c5cf">
  <img alt="License: MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043">
</p>

## Read this before anything else

- **Do not use it for security.** ML-DSA signing and verification do not yet
  conform to FIPS 204: internal round-trips pass, but the official test vectors
  fail and official signatures do not verify.
- **There is no real mesh yet.** Network DHT lookup, route discovery, NAT
  traversal, multi-hop circuits and onion route keys are stubs.
- **It is tested on loopback only.** The handshake runs over local UDP; there is
  no internet or lossy-network testing.

Every crate, the product and the repository share one name: Aether
(`aether-*` crates, `https://github.com/Sifr-Dev/Aether`).

## What it is

Aether is a vertically integrated P2P system: post-quantum cryptography
(ML-KEM-1024, ML-DSA-87), capability security, content-addressed storage, CRDTs
and a UDP transport, all written without external crates. Every library is
`#![no_std]` with `extern crate alloc`; the same crates build on Linux today, and
a dedicated microkernel target is the long-term direction.

This is a prototype in an early phase, not a working distributed OS. The UDP
handshake, hashes, AEAD, capability checks, Merkle tree and erasure coding are
implemented and tested. DHT routing RPCs, mesh route discovery, distributed
storage, WASM execution, the UI and all applications are incomplete or stubs.

## Current capabilities

- **SHA-3 / SHAKE** — Keccak-f[1600] with SHA3-256/512 and SHAKE128/256;
  round constants and rho offsets generated from formulas. `libs/aether-hash/src/sha3.rs`;
  5 tests including NIST empty-string vectors (`cargo test --workspace`).
- **ML-KEM-1024** — full NTT, CPAPKE and CCAKEM in
  `libs/aether-crypto/src/kyber.rs`; 3 unit tests plus 4 official NIST ACVP
  keygen/encaps/decaps vectors:
  `cargo test -p aether-crypto --features test-vectors`.
- **ML-DSA-87** — full NTT and key generation in
  `libs/aether-crypto/src/dilithium.rs`; key generation matches FIPS 204 and
  passes its official vector. Sign/verify round-trip internally but are **not
  yet FIPS 204 conformant**; the 3 official sign/verify checks are `#[ignore]`d
  with the divergence recorded rather than weakened.
- **AEAD** — XChaCha20-Poly1305 and AES-256-GCM with RFC 8439, NIST GCM and
  independent OpenSSL-derived vectors; 12 tests in
  `libs/aether-crypto/src/aead.rs`.
- **Identity and capabilities** — identity = SHA3-256(ML-DSA public key)
  (`libs/aether-identity`); capability rights, delegation and revocation with
  tested non-escalation (`libs/aether-capability`, 4 tests).
- **Content-addressed store** — `libs/aether-store/src/lib.rs`; `get` verifies
  the hash and declared size before returning data, with 5 tests covering
  missing, truncated and corrupted blocks.
- **UDP transport handshake** — `libs/aether-transport`; a real two-party
  Kyber + Dilithium handshake over loopback UDP reaches `Established`
  (`test_endpoint_handshake_over_udp`), with packet framing and an
  XChaCha20-Poly1305 encrypted channel.
- **DHT routing table** — `libs/aether-p2p/src/dht.rs`; 256 buckets, XOR
  distance, `find_closest`; 6 tests. Peer discovery RPCs are not implemented.
- **Onion packet build/peel** — `libs/aether-mesh/src/onion.rs`; one real test.
  Route discovery, circuit key exchange and multi-hop forwarding are not.
- **CRDT text and Merkle trees** — `libs/aether-sync`; text insert/delete
  (1 test) and Merkle root/diff over dynamic leaves (9 tests).
- **Erasure coding** — `libs/aether-diststore/src/erasure.rs`; encode/decode
  round-trip test. The distributed store itself returns explicit errors, and
  no peer placement exists.
- **Local database** — `libs/aether-db`; BTreeMap-backed KV, queue and document
  stores.
- **Deterministic build** — release profile uses fat LTO, one codegen unit and
  `panic = "abort"`; all crypto tables are generated from formulas.

The crate map and the design decisions are in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Quick start

```sh
git clone https://github.com/Sifr-Dev/Aether.git
cd Aether
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
```

Requirements: stable Rust (Edition 2024; CI uses `stable`). The tests are run
single-threaded because several crypto tests are intentionally state-sensitive.

Official conformance fixtures are behind a feature so published builds cannot
call the internal FIPS entry points:

```sh
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

## Verification

```sh
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

On my machine (Ryzen 7 7435HS, Linux, Rust 1.100.0) the workspace builds without
errors and the test run reports 64 passed, 0 failed, 0 ignored. The conformance
run keeps the 3 ML-DSA sign/verify checks ignored because the implementation does
not yet match FIPS 204. The counts and the per-crate breakdown are in
[docs/VERIFICATION.md](docs/VERIFICATION.md).

## Limitations

- **ML-DSA sign/verify do not yet conform to FIPS 204.** Internal round-trips
  pass; the official sigGen/sigVer vectors are ignored, and importing an official
  signature does not verify. Do not use this for signature security claims.
- **No real mesh:** DHT lookup over the network, route discovery, NAT traversal,
  multi-hop circuits and onion route keys are stubs. `route_message` uses a
  single hop with a zero key.
- **Transport is tested on loopback only:** the handshake runs over local UDP.
  No internet, NAT or lossy-network validation exists.
- **No persistence:** the content store and database are in memory; the store's
  `put`/`get` work in memory and do not survive process exit.
- **Distributed storage is not implemented:** `put`, `get` and `repair` return
  explicit errors; only erasure encode/decode is real.
- **No WASM execution:** the runtime parses a module header and returns
  `UnsupportedExecution` for compile/instantiate/call.
- **No UI and no applications:** the compositor, font and text layout are stubs;
  all nine `apps/` binaries print a placeholder line.
- **Relay:** store-and-forward works in memory; duplicate detection, TTL
  enforcement and persistence are absent.

## What it does not do

Aether does not run on real networks, does not persist its stores, does not
execute WebAssembly, and does not implement a mesh, distributed placement, a UI
or applications. Its ML-DSA signing and verification do not conform to FIPS 204.
The limits above are the scope of the prototype.

## License

MIT — see `LICENSE`.
