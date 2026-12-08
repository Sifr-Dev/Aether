# Verification — 2025-12-24

TLC jar downloaded from the documented URL:

```
curl -sSLo /tmp/opencode/tla2tools.jar \
  https://github.com/tlaplus/tlaplus/releases/download/v1.8.0/tla2tools.jar
# 4,514,300 bytes, sha256 05d7411488abe0abaa2a9f6c8cbb2a1cfa5003e25775b3b8e4c80999bb32f63e
```

Note: the jar served at the `v1.8.0` tag reports
`TLC2 Version 2026.12.03.193208 (rev: 5073dc5)` and a manifest
`Implementation-Version: 2.0 2025-07-07`; the committed logs in `results/`
were produced by `TLC2 Version 2.19 of 08 August 2024`. The numbers below still
match the committed logs exactly.

```
cd aether-tla && TLA_JAR=/tmp/opencode/tla2tools.jar sh run.sh
```

```
small:  675 states generated, 189 distinct states found, no error
large:  78003 states generated, 21141 distinct states found, no error
dup-id: Error: The invariant of TotalOrder is equal to FALSE
        -> expected; run.sh printed "expected: dup-id run reported a TotalOrder violation" and exited 0
```

`run-exit=0` (3.6 s total).

The newer TLC also emits warnings that `Idempotent`, `Commutative`,
`Associative`, `TotalOrder` and `RenderIsAFunctionOfState` are constant-level
formulas. That is by design: the spec defines them over `OpPool`/`States` as
static merge-algebra facts, and the comment at `AetherCrdtMerge.tla:50` says TLC
evaluates them once per state. The dup-id model still makes `TotalOrder`
evaluate to FALSE, so the deliberate violation is still caught.

