# Architecture

```
libs/aether-syscall   raw Linux syscall shim (getrandom, sockets, mmap)
libs/aether-hash      SHA-3 / SHAKE
libs/aether-crypto    ML-KEM-1024, ML-DSA-87, XChaCha20-Poly1305, AES-256-GCM
libs/aether-identity  identity and signing
libs/aether-capability rights, delegation, revocation
libs/aether-store     content-addressed block store
libs/aether-fs        directory map
libs/aether-transport UDP endpoint, handshake, packets, encrypted channel
libs/aether-relay     store-and-forward relay
libs/aether-p2p       DHT routing table and node
libs/aether-mesh      onion packets, routing table, circuit types
libs/aether-name      in-memory name records
libs/aether-sync      text CRDT, Merkle tree, sync protocol
libs/aether-diststore erasure coding and distributed-store interface
libs/aether-runtime   WASM module parsing (execution unsupported)
libs/aether-compute   jobs, credit ledger, scheduler interface
libs/aether-db        KV, queue and document stores
libs/aether-ui        scene/widget types and compositor interface
libs/aether-net       network simulation for tests
apps/                 nine application crates, currently stubs
```

The dependency chain is strictly bottom-up; there are no circular dependencies.

## Design decisions

- **Post-quantum only:** ML-KEM-1024 for KEM, ML-DSA-87 for signatures. No RSA,
  ECDSA, X25519 or hybrid fallback.
- **SHA-3 at layer 0:** content and identities are addressed by hash.
- **No external crates:** everything is owned code, `no_std` plus `alloc`.
- **Constant-time comparisons:** security comparisons use `util::ct_eq`.
- **Deterministic release builds:** fat LTO, one codegen unit, abort on panic.
