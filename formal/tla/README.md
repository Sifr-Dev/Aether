# Aether CRDT merge, specified in TLA+

Aether's sync layer (`libs/aether-sync/src/crdt.rs`) stores text as `CharItem` values keyed by `OpId { site, seq, ts }` and orders them by `(ts, seq, site)`. Its own documentation says the type "has the shape of a sequence CRDT but not its convergence behaviour" (`docs/ARCHITECTURE.md`): there is no merge function, no remote application of operations, and no tombstone exchange. `docs/LIMITS.md` lists "No CRDT convergence" as a known limit.

This repository specifies the merge such a type would need, and model-checks the properties that make it a join-semilattice: idempotence, commutativity, associativity, a total order over operation identifiers, determinism of the rendered sequence, monotonicity of replica state, convergence, and survival of tombstones across merges.

It is a specification. It does not change Aether, and it does not claim Aether already converges.

## What is modelled

- An operation is an insert of one character with an identifier: `[site, seq, ts, ch]`.
- A replica state is a set of operations plus a set of tombstoned operations.
- `Merge` is union of operations and union of tombstones.
- `Less` is the order Aether's `OpId` `Ord` impl already defines: `ts`, then `seq`, then `site`.
- `Render` is the set of live operations sorted by that order, so the rendered sequence is a function of state alone.
- Replicas start from arbitrary states and absorb each other's state in any order.

## Results

TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802), Java 11.

| config | operations | replicas | invariants | result | states generated | distinct |
| --- | --- | --- | --- | --- | --- | --- |
| `AetherCrdtMerge.cfg` | 2 | 2 | all 8, including Associative | no error found | 675 | 189 |
| `AetherCrdtMerge-large.cfg` | 4 | 2 | 7, Associative omitted | no error found | 78003 | 21141 |
| `AetherCrdtMerge-dup-id.cfg` | 2 with a shared `OpId` | 2 | `TotalOrder` | invariant is FALSE, as intended | n/a | n/a |

Logs are in `results/`. Both passing runs completed the whole state graph: depth 3, zero states left on the queue.

## What the third config shows

`OpId` carries no field that separates two operations sharing the same `(site, seq, ts)`. The order is total only while a site never issues two operations with the same `seq`. In `crdt.rs`, `seq` is the item count at insert time, so it is unique per site in practice and `TotalOrder` holds for Aether's real shape. If `seq` were ever reused, from a retry, a reconnect, or a restore from a snapshot with a stale counter, two operations would compare equal and the rendered order would depend on which one `Render` happened to pick. `AetherCrdtMerge-dup-id.cfg` makes that case explicit and TLC reports `TotalOrder` false in it.

## Limits

The models are finite and small, and TLC exhausts them, so the results are exhaustive for those models and not a proof for arbitrary sizes. `Associative` is checked only in the small model: it quantifies over triples of states, and at four operations that is 531441 triples per state, which is too slow to be worth it here. The spec does not model message loss, persistence, or the Rust implementation itself, so it says nothing about whether Aether's code matches this specification today.

## Running it

```sh
curl -LO https://github.com/tlaplus/tlaplus/releases/download/v1.8.0/tla2tools.jar
java -cp tla2tools.jar tlc2.TLC -cleanup -config AetherCrdtMerge.cfg AetherCrdtMerge.tla
java -cp tla2tools.jar tlc2.TLC -cleanup -config AetherCrdtMerge-large.cfg AetherCrdtMerge.tla
java -cp tla2tools.jar tlc2.TLC -cleanup -config AetherCrdtMerge-dup-id.cfg AetherCrdtMerge.tla
```

The last command exits with an invariant violation. That is the expected result.

## Licence

MIT. Mohamed Salahy, Salahy@tutanota.com.
