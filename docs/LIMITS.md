# Limits

**English** | [العربية](ar/LIMITS.md)

Aether is a prototype. The limits below are properties of the current tree, not
a backlog. Read them before using any crate, and do not deploy the transport or
the cryptography.

## Security

### What is implemented

| Function | Construction | Conformance |
| --- | --- | --- |
| Hash | Keccak-f[1600], SHA3-256, SHA3-512, SHAKE128, SHAKE256 | NIST known answers for empty input and `abc` pass |
| Key encapsulation | ML-KEM-1024 as specified by FIPS 203 | selected NIST ACVP key generation, encapsulation and decapsulation vectors pass |
| Signatures | ML-DSA-87 as specified by FIPS 204 | selected official vectors pass: key generation, deterministic and hedged signing, external and internal verification, modified-message and modified-hint rejection |
| AEAD | XChaCha20-Poly1305 and AES-256-GCM | published vectors pass |
| Randomness | Linux `getrandom` | failures are returned, not replaced with zeros |

These are post-quantum algorithms in the sense that ML-KEM and ML-DSA are the
NIST lattice standards. The implementation itself has no security review, no
formal analysis and no external audit.

### ML-DSA-87 is verified against selected vectors only

Key generation, deterministic signing, hedged signing and external and internal
verification reproduce the selected official NIST ACVP vectors. The official
modified-message and modified-hint cases are rejected. Passing selected vectors
is not a full conformance claim: the suite does not cover every ACVP group, the
implementation has no independent review, and it is not constant time.

The transport handshake uses this signing and verification path, so peer
authentication now rests on a scheme that matches the cited vectors. It still
has no formal analysis and no external audit.

### The code is not constant time

`aether-crypto::util` provides `ct_eq`, `ct_select` and `ct_swap`. They iterate
over the full buffer and avoid early exit for equal-length inputs. Those three
functions are the only constant-time components.

The ML-KEM and ML-DSA implementations are not constant time. They contain
data-dependent branches, rejection sampling loops whose iteration count depends
on secret values, and table indexing patterns that were not analysed for cache
timing. No timing measurement, statistical leakage test or side-channel review
has been run on any primitive. Do not treat the presence of `ct_eq` as evidence
that the cryptographic code is constant time.

### Capabilities are not enforced

A capability is an in-memory struct. It is not signed, not serialized, not
bound to a caller and not checked by any kernel or runtime boundary.
`Capability::new` grants every right in the mask. `check_access` checks only the
requested bit and ignores the declared type, target, issuer and resource hash.
The runtime never consults the capabilities passed to it.

Any security property that depends on capability enforcement is absent. Code
that calls `check_access` gets a bit test; code that does not call it is
unrestricted.

### The encrypted channel has no loss recovery or key update

The session key is shared by both directions. Each 24-byte nonce is
`direction || counter || zero padding`: one initiator-to-responder byte or one
responder-to-initiator byte, then the 64-bit little-endian send counter, then
fifteen zero bytes. The two directions therefore never produce the same nonce
for the same sequence number.

The receiver derives the next expected nonce from its own receive counter and
rejects a record whose nonce differs. A replayed old record is refused. There is
no sliding replay window, so reordered or dropped records fail permanently
rather than being buffered or retransmitted.

In the established state both peers encrypt the complete frame sequence as one
AEAD record, and stream frame data is plaintext inside that record. The send and
receive paths apply encryption at the same layer.

There is no key update, no transcript hash and no finished message. The packet
header, including the connection identifier and packet number, is outside the
AEAD and is not authenticated. The design intends forward secrecy by generating
a fresh KEM key per handshake, but no review or test establishes that property.

### The transport is unauthenticated at the network layer

The connection identifier is chosen by the initiator and is not covered by
either signature. There is no address validation and no cookie exchange. The
endpoint has no defence against connection-id confusion or resource
exhaustion.

### No audit

No part of this repository has been reviewed by an independent cryptographer or
security engineer. The test vectors show that selected outputs match published
values. They do not show that the implementation is free of faults, side
channels, memory-safety problems or protocol errors.

## Functional

- **No persistence.** The content store, directories, database, names, relay
  queue and credit ledger are in process memory. Nothing survives exit.
- **No distributed storage.** `DistributedStore::put`, `get` and `repair`
  return errors. Erasure encoding exists, but decoding requires every original
  data shard; parity reconstruction is not implemented.
- **No DHT lookup.** The routing table and RPC encoders exist. `find_peer`
  checks the local table and then fails. Bootstrap does not populate the table.
- **No mesh.** Onion build and peel work with caller-supplied keys. There is no
  circuit establishment, no key exchange, no route discovery and no forwarding.
  `route_message` produces a single hop with a zero key.
- **No WebAssembly execution.** Only the eight-byte module header is parsed.
  Compilation, instantiation and calls return `UnsupportedExecution`.
- **No user interface.** The compositor has no backend, text measurement is a
  monospace approximation, and no frame is rendered.
- **No applications.** All nine binaries print a placeholder.
- **No name system.** Records are in memory, signatures are zero and never
  verified, and expiry uses the monotonic clock.
- **No relay forwarding.** The queue stores, deduplicates and expires entries.
  It does not forward them.
- **No CRDT convergence.** The text type has CRDT-shaped identifiers but no
  merge or remote operation application. The other declared CRDT variants are
  unused. The filesystem and database are not CRDTs.
- **No sync protocol.** `SyncSession::reconcile` returns `Ok(None)`.

## Platform

- The syscall shim is x86_64 Linux inline assembly. The `aarch64` target listed
  in `rust-toolchain.toml` is not supported by that assembly and is not tested.
- The UDP socket is IPv6 only. IPv4, dual-stack and address discovery are not
  implemented.
- The libraries build for `x86_64-unknown-none`, but the syscall layer issues
  Linux syscall numbers and does not run on bare metal.
- Tests bind fixed loopback ports 51000 and 51001. A busy port makes the
  transport test fail before it exercises the handshake.
- The wire format has no version field, algorithm negotiation or extension
  mechanism. The handshake message is a fixed 8787 bytes.

## Operational

- No benchmark suite exists, so the repository makes no performance claims.
- No fuzzing, property testing or chaos run is part of the suite. The network
  simulation crate exists but no test uses it.
- CI runs a workspace build and the single-threaded test suite on stable. It
  does not run the conformance feature, the bare-metal build, Clippy, rustfmt or
  any security tool.
- The repository has no release, package or published artefact.
- Every primitive is implemented in this repository. There is no independently
  maintained cryptographic library to fall back on if a fault is found here.

## Use

Do not use Aether to protect data, authenticate a peer, sign a message or carry
traffic over a network. The cryptography passes selected vectors but is not
constant time and has no review, the capability model is not enforced, and the
channel has no loss recovery, key update or authenticated transcript. The code is
a research prototype for reading and for continued development.
