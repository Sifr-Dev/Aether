# Architecture

**English** | [العربية](ar/ARCHITECTURE.md)

Aether is a Cargo workspace of 19 `#![no_std]` libraries and 9 binary crates.
The libraries never link the Rust standard library; types that need dynamic
storage use `alloc`. The only operating system interface is the small syscall
shim in `aether-syscall`, which issues x86_64 Linux syscalls with inline
assembly. There are no external dependencies: `Cargo.lock` lists only the
workspace members.

The workspace is a prototype of a peer-to-peer system. It is not an operating
system: no kernel, scheduler, address space, object table or capability
enforcement exists. The libraries implement several of the pieces such a system
would use, and the sections below describe exactly which parts.

## Workspace layout

```
libs/aether-syscall    raw Linux syscalls: sockets, getrandom, clock, mmap, files
libs/aether-hash       Keccak-f[1600], SHA3-256/512, SHAKE128/256
libs/aether-crypto     ML-KEM-1024, ML-DSA-87, XChaCha20-Poly1305, AES-256-GCM
libs/aether-identity   identity as SHA3-256 of an ML-DSA-87 public key
libs/aether-capability rights masks, delegation and revocation values
libs/aether-store      in-memory content-addressed block store
libs/aether-fs         in-memory name to content-hash directory
libs/aether-transport  UDP endpoint, handshake, packet framing, encrypted channel
libs/aether-relay      in-memory store-and-forward queue
libs/aether-p2p        Kademlia-shaped routing table, RPC encoding, node facade
libs/aether-mesh       onion packet build and peel, route table, circuit type
libs/aether-name       in-memory names with expiry
libs/aether-sync       text buffer with CRDT-shaped identifiers, Merkle tree
libs/aether-diststore  GF(2^8) erasure encoding, distributed store facade
libs/aether-runtime    WebAssembly header parsing
libs/aether-compute    job types, credit ledger, scheduler facade
libs/aether-db         key-value, queue and document stores
libs/aether-ui         geometry, scene and widget types, text measurement
libs/aether-net        deterministic network simulation for tests
apps/                  nine binaries that print a placeholder
```

Dependencies point upward through the layers and there are no cycles. The
actual edges are:

| Crate | Depends on |
| --- | --- |
| `aether-syscall`, `aether-hash`, `aether-fs`, `aether-ui`, `aether-net` | nothing |
| `aether-crypto` | hash, syscall |
| `aether-identity` | crypto, hash |
| `aether-capability` | identity, hash |
| `aether-store` | hash |
| `aether-transport` | crypto, identity, hash, syscall |
| `aether-relay` | identity, hash, syscall |
| `aether-p2p` | crypto, identity, transport, hash |
| `aether-mesh` | crypto, identity |
| `aether-name` | crypto, identity, hash, syscall |
| `aether-sync` | hash |
| `aether-diststore` | crypto, hash, identity, store |
| `aether-runtime` | crypto, capability, hash |
| `aether-compute` | runtime, identity, capability, hash |
| `aether-db` | hash |

The dependency graph is narrower than the layering suggests. The filesystem
does not use the block store, the database does not use CRDTs, and the network
simulation is not used by the transport tests.

## Object model

There is no kernel object table and no handle namespace. The unit of exchange
is a byte string addressed by its SHA3-256 digest and length:

```rust
pub struct BlockRef {
    pub hash: [u8; 32],
    pub size: u32,
}
```

`ContentStore::put` hashes the complete slice passed by the caller and stores
it under that digest. The declared size is checked before any read returns
data. This is the whole object model: identity, content and messages are all
byte strings with a 32-byte digest.

Identity is a second, separate value type:

```rust
pub struct Identity { id: [u8; 32] }
```

`Identity::from_public_key` computes `SHA3-256` over the 2592-byte ML-DSA-87
public key. `verify_identity` recomputes the digest and compares it. There is
no certificate format, no key directory and no binding between an identity and
a network address; the transport obtains the remote public key from the
handshake and derives the identity from it.

A capability is a plain value:

```rust
pub struct Capability {
    pub target: Identity,
    pub cap_type: CapabilityType,
    pub resource_hash: [u8; 32],
    pub rights_mask: u64,
    pub issuer: Identity,
}
```

The object model is therefore value based and in memory. Serialization,
persistent identity, signed capabilities and an enforced object table are not
implemented. A process that holds a `Capability` value is not restricted by it;
the restriction exists only where calling code chooses to call `check_access`.

## Capability model

`CapabilityType` has four named rights and a custom space:

| Right | Bit |
| --- | --- |
| `Read` | 0 |
| `Write` | 1 |
| `Execute` | 2 |
| `Admin` | 3 |
| `Custom(n)`, `n < 60` | `n + 4` |

`Capability::new` sets `rights_mask` to `u64::MAX`, so a freshly created
capability grants every right, not only its declared `cap_type`.
`check_access(requested)` looks only at the bit for `requested` in the mask. It
does not compare `requested` with `cap_type`, does not check `target` against a
caller, does not validate `issuer`, and does not look at `resource_hash`.

`delegate(new_target, mask)` returns a new value whose rights are the
intersection of the current mask and the requested mask. An empty intersection
returns `None`. `revoke()` returns a value with a zero mask. Delegation keeps
the original issuer and does not record the delegating identity, so the result
is not a verifiable chain.

Capabilities are not signed and carry no expiry, serial number or revocation
list. The runtime accepts a `Vec<Capability>` on instantiation but never
consults it. The capability layer is a data model for rights masks, not a
security boundary.

## Storage

### Content store

`ContentStore` is a `BTreeMap<[u8; 32], Vec<u8>>`. `put` computes
`SHA3-256(data)` and stores the complete slice. `get` and `verify` first check
that the stored length equals `BlockRef::size`, then recompute the digest and
compare it with `BlockRef::hash`. Missing, truncated, extended and corrupted
entries return distinct errors.

`BLOCK_SIZE` is declared as 4096 but `put` does not split input; one stored
entry is one caller-supplied slice of any length. The store does not persist,
encrypt, garbage collect or deduplicate beyond the map key.

### Directories and database

`Directory` is a `Vec` of `(name, content hash, is_directory)`. It rejects a
duplicate name and supports exact lookup. It is not a CRDT and has no merge
operation. `Database` contains a collection name map; `KvStore` is a
`BTreeMap<Vec<u8>, Vec<u8>>`, `MessageQueue` is a `VecDeque`, and
`DocumentStore` keys documents by their SHA3-256 digest. All of it is in
process memory.

### Distributed storage

`aether-diststore` implements erasure encoding over GF(2^8) with the reduction
polynomial `x^8 + x^4 + x^3 + x^2 + 1`. `encode(data, data_shards,
parity_shards)` splits the padded input into data shards and computes parity
with Vandermonde coefficients.

`decode` does not invert the matrix. It concatenates the first `data_shards`
shards and therefore only works when every original data shard is present.
`DistributedStore::put`, `get` and `repair` return explicit errors. The default
policy is 8 data shards, 4 parity shards, replication factor 3 and an
encryption flag that no code reads.

## Transport

### Endpoint and framing

`Endpoint` binds one IPv6 UDP socket (`AF_INET6`, `SOCK_DGRAM`) on `[::]`. It
keeps a `BTreeMap<u64, Connection>` keyed by a connection identifier chosen by
the initiator. Every packet begins with a 16-byte header:

```
0..8    connection id, big endian
8..16   packet number, big endian
```

The payload is a sequence of frames. Frame type `0x00` is padding, `0x02` is an
acknowledgement, `0x06` is handshake data at an offset, and `0x08` is stream
data with a stream id and offset. Lengths in the `0x06` and `0x08` frames are
16-bit big endian values.

### Handshake

The handshake is two messages and one network round trip. Each message is 8787
bytes:

| Direction | Contents |
| --- | --- |
| initiator to responder | ML-KEM-1024 public key (1568), ML-DSA-87 public key (2592), ML-DSA signature over the KEM public key (4627) |
| responder to initiator | ML-KEM-1024 ciphertext (1568), ML-DSA-87 public key (2592), ML-DSA signature over the ciphertext and the initiator's KEM public key (4627) |

The responder verifies the initiator signature, encapsulates to the initiator's
KEM key, signs the ciphertext together with that KEM key, and derives the
session key. The initiator verifies the responder signature, decapsulates, and
derives the same key. The key derivation is:

```
session_key = SHA3-256(shared_secret || "aether-session-v1-00000000000000")
```

The transcript is not hashed as a whole, there are no finished messages, and
the connection identifier is not authenticated. The responder assumes exactly
one 8787-byte handshake message; the connection code uses that literal length
when it decides that a handshake message is complete.

The handshake authenticates possession of an ML-DSA-87 secret key with the FIPS
204 signature and verification algorithms. Selected official NIST ACVP vectors
for key generation, deterministic and hedged signing, external and internal
verification, and the rejection cases pass. The signature covers the KEM public
key (initiator) or the ciphertext together with that KEM key (responder). The
connection identifier and the rest of the transcript are not signed, and its
security properties have not been reviewed.

### Encrypted channel and stream state

`EncryptedChannel` wraps XChaCha20-Poly1305 with a 32-byte session key. Each
record is `[24-byte nonce][ciphertext][16-byte tag]`. The nonce is one direction
byte (`0` initiator to responder, `1` responder to initiator), an 8-byte
little-endian send counter, and 15 zero bytes. Both peers use the same session
key, but the direction byte makes the two nonce sequences disjoint.

`EncryptedChannel::new` takes the local direction and derives the peer's
receive direction. The decrypt path computes the expected nonce from the receive
counter and rejects any other value, so a replayed, reordered or misdirected
record fails before decryption. Each counter starts at zero and increments per
record. There is no key update and no sliding replay window.

In the established state the send path encodes the frames, encrypts the complete
frame sequence as the AEAD payload, and prepends the packet header. The receive
path decrypts the complete frame sequence and then parses frames; stream frame
data is not encrypted a second time. The two paths therefore apply encryption at
the same layer. Packet acknowledgements are decoded and ignored. The handshake
send buffer is marked acknowledged immediately after a packet is produced, so
there is no loss recovery, retransmission, round-trip estimate or congestion
control. There is no connection migration.

The loopback endpoint test drives the handshake to `Established`. A separate
connection-level test completes the handshake and exchanges a message in each
direction, exercising the established-state path without a network socket.

## Peer routing and mesh

`aether-p2p` implements a Kademlia-shaped routing table with `K = 20` and
`ALPHA = 3`. It allocates 256 buckets. A peer is placed in the bucket indexed by
the number of leading zero bits of `XOR(local_id, peer_id)`. Insertion is most
recent first; a duplicate moves to the front, and a full bucket returns `false`.
Buckets never split.

`find_closest` scans every bucket and keeps the `k` peers with the smallest
first four bytes of XOR distance. Distances that share those four bytes are
ordered arbitrarily. RPC messages for Ping, Pong, FindNode and FindNodeReply
have binary encoders and decoders and are handled on established connections.
`P2PNode::find_peer` checks the local table and then returns `PeerNotFound`; it
does not perform an iterative lookup. Bootstrap connects to seed addresses but
does not insert the seeds into the routing table. Peer discovery and NAT
traversal return empty or false values.

`aether-mesh` builds and peels onion layers with XChaCha20-Poly1305. Each layer
is `[nonce][tag][ciphertext]`, and the plaintext is `[next hop identity][inner
payload]`. The caller supplies one 32-byte key per hop; no circuit key exchange
exists. `MAX_HOPS` is 8 and `ONION_LAYER_SIZE` is 1024; neither constant is
enforced by the packet code. `MeshNode::route_message` builds a single-hop packet for the target with
an all-zero key. The route table maps target to next hop and latency, and the
circuit type only stores its fields.

## CRDTs and synchronisation

The only sequence type is `TextCrdt`. It stores `CharItem` values with an
`OpId { site, seq, ts }`, a character, a deleted flag and optional left and
right parents. Insert walks visible characters to the requested position and
places a new item with `seq` equal to the current item count. Delete marks a
visible item as deleted. `get_hash` absorbs sequence number, site, character
and deleted flag into SHA3-256.

The type has the shape of a sequence CRDT but not its convergence behaviour.
It has no `merge`, no remote operation application, no tombstone exchange and
no ordering rule that uses concurrent `OpId` values. `insert` ignores the
timestamp for placement. The `CrdtValue` enum also declares map, list, counter,
boolean and bytes variants, none of which has an implementation.

The Merkle tree is real. Leaves are `SHA3-256` of inserted data, internal nodes
hash the concatenation of their children, an odd node is paired with itself,
and `insert` updates the affected path. `root_hash` returns the top hash, and
`diff` descends from the root and reports differing leaf indices. The tree is
append-only; there is no deletion or rebalancing.

`SyncSession::reconcile` returns `Ok(None)`. No state is transferred, no delta
is applied and no peer session is driven.

## Names, relay and compute

`NameResolver` holds records in a `BTreeMap`. Registration always writes an
all-zero signature and `resolve` never verifies one. Expiry is 86400 seconds
from `CLOCK_MONOTONIC`, not wall-clock time, so the value is an uptime deadline.

`StoreAndForward` keeps messages in a `Vec`. It rejects a duplicate
`(recipient, data)` pair and prunes entries whose expiry has passed. It does not
forward, persist, or authenticate the sender.

`WasmModule::parse` accepts the eight-byte WebAssembly header and version 1 and
takes ownership of the bytes. `compile`, `instantiate` and `call` return
`UnsupportedExecution`. The compute scheduler returns `NoAvailableWorker`, and
`verify_result` returns an invalid result. `CreditLedger` records spent
serial numbers in a `BTreeSet`.

`aether-ui` defines geometry, a scene tree, widgets, a monospace width
approximation and an empty compositor. `aether-net` provides a deterministic
packet-loss simulation that no other crate uses.
