# Verification

This page records what was run against the current tree and what those runs
prove. The commands were executed on 2025-07-07 on an AMD Ryzen 7 7435HS
running Linux 7.3.6, with `TMPDIR` set to a local cache directory and a separate
Cargo target directory.

Two toolchains were used:

| Toolchain | Versions |
| --- | --- |
| pinned by `rust-toolchain.toml` (`nightly-2025-01-06`) | rustc 1.98.0-nightly (f46ec5218 2025-01-06), cargo 1.98.0-nightly (a335d47ff 2025-01-06) |
| stable, as used by CI | rustc 1.100.0 (0ef1bc386 2025-01-06), cargo 1.100.0 (3acc79c0c 2025-01-06) |

## Commands and results

### Workspace build

```sh
cargo build --workspace --locked
```

Exit status 0. All 28 workspace members compile. The build produces no
compiler warnings under the pinned toolchain. The stable run below records the
two manifest warnings it emits instead.

### Workspace tests

```sh
cargo test --workspace --locked -- --test-threads=1
```

Exit status 0. **69 passed, 0 failed, 0 ignored.** The distribution is:

| Crate | Tests | What they cover |
| --- | --- | --- |
| `aether-crypto` | 27 | 12 AEAD, 12 ML-DSA-87, 3 ML-KEM-1024 |
| `aether-sync` | 10 | 1 text buffer, 9 Merkle tree |
| `aether-p2p` | 6 | bucket placement, XOR distance, insertion, closest peers |
| `aether-transport` | 6 | 4 channel nonce/replay tests, 1 connection message exchange, 1 UDP handshake |
| `aether-hash` | 5 | NIST known answers for SHA3-256, SHA3-512, SHAKE128, SHAKE256 |
| `aether-store` | 5 | intact, missing, wrong size, corrupted content, corrupted length |
| `aether-capability` | 4 | custom right bits, range, delegation, empty delegation |
| `aether-runtime` | 4 | header parsing, rejection, unsupported execution |
| `aether-diststore` | 1 | erasure encode and decode with all data shards present |
| `aether-mesh` | 1 | three-hop onion build and peel |

The remaining crates, including all nine applications, register no tests:
`aether-syscall`, `aether-identity`, `aether-fs`, `aether-relay`,
`aether-name`, `aether-db`, `aether-compute`, `aether-ui`, `aether-net`.

The suite also passes on stable:

```sh
cargo +1.100.0 test --workspace --locked -- --test-threads=1
```

Exit status 0, **69 passed, 0 failed, 0 ignored**. That run emits two manifest
warnings:

```
warning: unused dependency `aether-hash`     (apps/fileshare)
warning: unused dependency `aether-identity` (apps/messenger)
```

The transport test binds fixed ports 51000 and 51001 on `::1`, which is why the
suite is run single-threaded. Several tests in `aether-p2p` generate ML-DSA keys,
which makes that crate the slowest part of the run.

### NIST conformance fixtures

The official ML-KEM and ML-DSA fixtures live behind the `test-vectors` feature,
so a plain build cannot call the internal entry points they need.

```sh
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

Exit status 0. **39 passed, 0 failed, 0 ignored.** The run contains:

- 27 `aether-crypto` unit tests.
- 4 ML-KEM-1024 checks against official NIST ACVP vectors: key generation,
  deterministic encapsulation, valid decapsulation, and implicit rejection of
  a modified ciphertext. All pass.
- 8 ML-DSA-87 checks against official NIST ACVP vectors: key generation,
  deterministic signing, hedged signing, external verification of a valid
  signature, internal-interface verification, rejection of a modified message,
  rejection of a modified hint, and a roundtrip regression. All pass.

The fixture provenance, including the upstream commit and the SHA-256 of every
source file, is in `libs/aether-crypto/tests/vectors/PROVENANCE.md`.

### Bare-metal target build

```sh
cargo build --workspace --lib --locked --target x86_64-unknown-none
```

Exit status 0. All 19 libraries compile for `x86_64-unknown-none` with the
pinned nightly, including `aether-syscall`, whose inline assembly is accepted
for that architecture.

This is a compile check. It does not link a kernel, supply a global allocator,
run any code, or prove that the syscall shim can work outside Linux. The
`aether-syscall` functions issue Linux syscall numbers and would not return on
a bare target.

### Applications

All nine application binaries build. Executed directly, each prints a two-line
placeholder and exits. No application performs network, storage or user
interface work. For example, the messenger binary prints its name and the
sentence "This binary will be built once all libraries are complete." The other
eight follow the same pattern.

## What the tests establish

- Keccak-f[1600] produces the NIST digest for the empty string under SHA3-256,
  SHA3-512, SHAKE128 and SHAKE256, and for `abc` under SHA3-256. No longer
  message, multi-block absorption or incremental squeeze equivalence is tested.
- ML-KEM-1024 key generation, encapsulation and decapsulation reproduce the
  official ACVP result for the selected vectors, including the specified
  implicit rejection value for a modified ciphertext.
- ML-DSA-87 key generation, deterministic and hedged signing, and external and
  internal verification reproduce the selected official ACVP results. The
  modified-message and modified-hint cases are rejected.
- XChaCha20-Poly1305 and AES-256-GCM match the cited RFC 8439, NIST GCM, IETF
  and OpenSSL-derived vectors, reject a wrong key, and round-trip.
- The encrypted channel derives a direction byte into every nonce. A test
  iterates 4096 sequence numbers and asserts that the two directions never
  produce the same nonce, and another test confirms that opposite directions can
  exchange records under the same session key while a channel rejects a record
  from its own direction. Nonce tampering, replay and short buffers are rejected.
- A connection-level test completes the handshake and delivers one message in
  each direction through the established-state frame path.
- A content block is returned only when both its stored length and its digest
  match the reference.
- Capability delegation cannot add a right that the delegating mask does not
  contain.
- The Merkle root and leaf diff match hand-computed trees for 0, 1, 2, 3, 10,
  11, 20 and uneven leaf counts.
- Two endpoints on loopback complete the ML-KEM plus ML-DSA handshake and both
  report `Established`.

## What the tests do not establish

- **Full ML-DSA-87 conformance beyond the selected vectors.** The included
  ACVP groups pass, but the repository does not run the complete ACVP suite and
  makes no interoperability claim beyond those fixtures.
- **Constant-time behaviour.** No timing harness, statistical test or
  side-channel review exists. The utility comparisons are branch-free over
  equal-length inputs, but the KEM and signature code contains data-dependent
  branches and table indexing.
- **Transport data transfer over UDP.** The loopback test stops at `Established`
  and does not send an application message. The connection-level test covers
  message delivery in both directions but bypasses the socket and the endpoint.
- **Loss, reordering, duplication or congestion.** The acknowledgement frame is
  ignored, handshake packets are marked delivered immediately, and the receiving
  channel accepts only the next contiguous nonce. There is no retransmission or
  sliding replay window.
- **Any network beyond loopback.** There is no test over a real interface, NAT,
  IPv4, packet loss or a long delay.
- **Persistence.** No test restarts a process and reads data back.
- **Concurrent or multi-peer operation.** No test runs more than two endpoints,
  and no test exercises more than one writer to a store or CRDT.
- **Malformed input handling.** The packet and RPC decoders have unit-level
  bounds checks but no fuzzing or corpus.
- **Distributed storage recovery.** The erasure test decodes with every data
  shard intact. Parity-based reconstruction is not implemented.
- **WebAssembly execution, UI rendering, applications, relay forwarding, name
  resolution over a network, DHT lookup and mesh routing.** None of these paths
  has an executing implementation, so no test can cover them.
- **Performance.** There is no benchmark suite. This repository makes no
  throughput, latency or memory claims.
- **Reproducible builds.** The release profile is configured for optimisation,
  but no reproducibility check compares two builds.

## Continuous integration

`.github/workflows/ci.yml` runs two commands on stable Rust for pushes to
`main` and for pull requests:

```sh
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
```

It does not run the `test-vectors` feature, the bare-metal target, Clippy,
rustfmt, a fuzz target or a benchmark.
