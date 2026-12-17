**English** | [العربية](README.ar.md)

<p align="center"><img src="https://raw.githubusercontent.com/Sifr-Dev/aether/main/.github/banner.svg" alt="Aether" width="72" height="72"></p>

# Aether

[![CI](https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml/badge.svg)](https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml)

A prototype of a peer-to-peer system in `no_std` Rust, with its own post-quantum
key encapsulation and signatures, capability-shaped access control,
content-addressed storage, a Merkle tree and a UDP transport. No external
crates: the workspace is the whole dependency graph.

This is a research prototype. It is not a working distributed operating system
and it is not safe to use for security.

## Scope and status

What runs today:

- Keccak-f[1600] with SHA3-256, SHA3-512, SHAKE128 and SHAKE256.
- ML-KEM-1024 key generation, encapsulation and decapsulation. Selected official
  NIST ACVP vectors pass, including implicit rejection of a modified ciphertext.
- ML-DSA-87 key generation, deterministic and hedged signing, and external and
  internal verification. Selected official NIST ACVP vectors pass, including the
  modified-message and modified-hint rejection cases.
- XChaCha20-Poly1305 and AES-256-GCM with published vectors and round-trip
  tests.
- A transport channel whose per-direction nonces, mandatory nonce checking and
  packet-level encryption give the established state a working application data
  path.
- In-memory content addressing that verifies both digest and declared length
  before returning a block.
- A capability rights-mask type where delegation cannot add rights.
- A Merkle tree with root hashes and leaf difference reporting.
- Three-hop onion packet build and peel with caller-supplied keys.
- A two-party ML-KEM and ML-DSA handshake over loopback UDP that reaches
  `Established`.
- Nine application binaries that compile and print a placeholder.

What exists only as a design or a partial implementation:

- No loss recovery. Acknowledgements are decoded and ignored, packets are never
  retransmitted, and out-of-order records are rejected rather than buffered.
- The channel has no key update, transcript hash or finished message, and the
  packet header (connection id and packet number) is not authenticated by the
  AEAD.
- No mesh network: no route discovery, circuit key exchange, multi-hop
  forwarding, NAT traversal or DHT lookup.
- No persistence: stores, names, queues and directories live in process memory.
- No distributed storage: erasure encoding exists, but the store returns errors
  and decoding requires every original data shard.
- No WebAssembly execution. Only the module header is parsed.
- No user interface rendering and no application behaviour.

## What it is

Aether explores a small set of ideas in one workspace: identity as a hash of a
post-quantum public key, content addressed by SHA3-256, access expressed as
capability rights, state summarised by a Merkle tree, and a transport that uses
ML-DSA for peer signatures and ML-KEM to agree a key. Every library is
`#![no_std]` and uses `alloc` where it needs dynamic storage. The only operating
system interface is a raw x86_64 Linux syscall shim.

The workspace is 28 crates: 19 libraries and 9 binaries. The libraries compile
for `x86_64-unknown-none` as a check that they do not depend on the standard
library. They do not run on bare metal; the syscall shim is Linux specific.

## Build and test

Requirements: Linux on x86_64, a Rust toolchain with Edition 2024 support, and
no network access for dependencies because there are none.

```sh
git clone https://github.com/Sifr-Dev/Aether.git
cd Aether
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
```

The transport test binds fixed loopback ports 51000 and 51001, so the suite is
run single-threaded.

The official NIST fixtures are behind a feature so a normal build cannot reach
the internal entry points they need:

```sh
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

The bare-metal compile check:

```sh
cargo build --workspace --lib --locked --target x86_64-unknown-none
```

Verified on 2025-07-07 with rustc 1.100.0 stable and with the pinned
`nightly-2025-01-06`:

- Workspace build: exit 0, no errors, no warnings in the libraries.
- Workspace tests: 69 passed, 0 failed, 0 ignored.
- Conformance feature: 39 passed, 0 failed, 0 ignored. All selected ML-DSA
  signing, verification and rejection vectors run.
- Bare-metal target: all 19 libraries compile for `x86_64-unknown-none`.

The per-crate breakdown and the list of what the tests do not prove are in
[docs/VERIFICATION.md](docs/VERIFICATION.md).

## Benchmarks (measured 2026-12-15)

Test-suite timing measured with [`scripts/bench.sh`](scripts/bench.sh); this
measures the existing test suite's wall time, not cryptographic micro-benchmarks.

- Hardware: AMD Ryzen 7 7435HS, Linux 7.3.6-zen1-1-zen, 16 threads
- Command: `/usr/bin/time -v cargo test --workspace --locked -- --test-threads=1`
- Measured duration: 9.60s elapsed wall clock (9.13s user, 0.34s system)
- Tests: 69 passed, 0 failed, 0 ignored

## Run an application

The binaries are placeholders, built to keep the application crates in the
workspace:

```sh
cargo run -p aether-messenger
```

Each of the nine applications prints its name and a sentence stating that it
will be built once the libraries are complete. None opens a socket, reads a
file or renders anything.

## Repository layout

```
libs/aether-syscall    x86_64 Linux syscalls
libs/aether-hash       SHA-3 and SHAKE
libs/aether-crypto     ML-KEM-1024, ML-DSA-87, XChaCha20-Poly1305, AES-256-GCM
libs/aether-identity   identity as a hash of an ML-DSA public key
libs/aether-capability rights masks, delegation, revocation
libs/aether-store      content-addressed block store
libs/aether-fs         name to content-hash directory
libs/aether-transport  UDP endpoint, handshake, framing, channel
libs/aether-relay      store-and-forward queue
libs/aether-p2p        routing table, RPC encoding, node facade
libs/aether-mesh       onion packets, route table, circuit type
libs/aether-name       in-memory names with expiry
libs/aether-sync       text buffer and Merkle tree
libs/aether-diststore  erasure coding and store facade
libs/aether-runtime    WebAssembly header parsing
libs/aether-compute    jobs, credit ledger, scheduler facade
libs/aether-db         key-value, queue and document stores
libs/aether-ui         geometry, scene and widget types
libs/aether-net        network simulation for tests
apps/                  nine placeholder binaries
```

The [architecture document](docs/ARCHITECTURE.md) describes the object model,
capability model, storage, transport and the CRDT and sync types that exist.

## Security status

The cryptographic constructions are ML-KEM-1024 (FIPS 203), ML-DSA-87
(FIPS 204), XChaCha20-Poly1305, AES-256-GCM, SHA3-256 and SHAKE. The ML-KEM
implementation passes the selected official vectors. The ML-DSA implementation
reproduces the selected official vectors for key generation, deterministic and
hedged signing, external and internal verification, and the two rejection cases.
Those are selected vectors, not a full conformance or interoperability claim.

The code is not constant time. Only `ct_eq`, `ct_select` and `ct_swap` are
written for constant-time comparison; the KEM and signature code contains
data-dependent branches and table lookups that have not been analysed. No timing
tests have been run.

The transport now gives each direction its own nonce space, checks every received
nonce against the expected sequence number, and encrypts the whole frame
sequence at packet level. It still has no loss recovery, replay window, key
update or authenticated transcript, and its packet header is not covered by the
AEAD.

No part of Aether has been reviewed by an independent cryptographer or security
engineer. There has been no audit, no fuzzing campaign and no formal analysis.
The capability model is not enforced by any boundary. Do not use this code to
protect data, authenticate a peer or carry traffic.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Verification](docs/VERIFICATION.md)
- [Arabic documentation](docs/ar/)
- [NIST fixture provenance](libs/aether-crypto/tests/vectors/PROVENANCE.md)

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="assets/brand/lockup-horizontal-light.svg"><img src="assets/brand/lockup-horizontal-dark.svg" alt="Sifr" width="240"></picture><br><sub><a href="https://sifr.is-a.dev/p/aether/">Aether</a> · part of <a href="https://sifr.is-a.dev">Sifr</a> · <a href="assets/brand/README.md">Brand assets</a></sub></p>

## License

MIT. Copyright (c) 2026 Mohamed Salahi. See [LICENSE](LICENSE).
