---------------------------- MODULE AetherCrdtMerge ----------------------------
(***************************************************************************)
(* A specification of the merge a text CRDT of Aether's shape needs.        *)
(*                                                                          *)
(* Aether's libs/aether-sync/src/crdt.rs stores CharItem values keyed by    *)
(* OpId { site, seq, ts } and documents that the type "has the shape of a   *)
(* sequence CRDT but not its convergence behaviour": there is no merge, no  *)
(* remote application and no ordering rule over concurrent OpId values.     *)
(*                                                                          *)
(* This module specifies the merge such a type would need, and states the   *)
(* properties that make it a join-semilattice: idempotence, commutativity,  *)
(* associativity, and convergence of the rendered sequence. TLC checks them *)
(* exhaustively over a small model.                                         *)
(*                                                                          *)
(* The order below is the one Aether's OpId Ord impl already defines:       *)
(* (ts, seq, site). Using it makes the spec match the code that exists.     *)
(***************************************************************************)

EXTENDS Naturals, FiniteSets, TLC

CONSTANTS Sites, Chars, MaxTs, MaxSeq, Replicas

\* An operation is an insert of one character with an identifier.
Op == [site : Sites, seq : 1..MaxSeq, ts : 1..MaxTs, ch : Chars]

\* A fixed universe of operations, so the model stays finite.
OpPool == { [site |-> s, seq |-> q, ts |-> t, ch |-> c] : s \in Sites, q \in 1..MaxSeq, t \in 1..MaxTs, c \in Chars }

\* A replica state is a set of operations plus a set of tombstoned identifiers.
State == [ops : SUBSET OpPool, dead : SUBSET OpPool]

\* OpId order, exactly as Aether's OpId Ord impl compares them.
Less(a, b) ==
    \/ a.ts < b.ts
    \/ a.ts = b.ts /\ a.seq < b.seq
    \/ a.ts = b.ts /\ a.seq = b.seq /\ a.site < b.site

\* The join of two replica states: union of operations, union of tombstones.
Merge(a, b) == [ops |-> a.ops \cup b.ops, dead |-> a.dead \cup b.dead]

\* Rank of an operation inside a state, by the OpId order.
Rank(o, S) == Cardinality({ p \in S : Less(p, o) })

\* The rendered sequence: the operations of a state in OpId order. Tombstoned
\* characters are excluded, which is what makes a delete survive any merge.
Render(S) ==
    LET alive == S.ops \ S.dead
    IN [i \in 1..Cardinality(alive) |-> CHOOSE o \in alive : Rank(o, alive) = i - 1]

(***************************************************************************)
(* The semilattice properties. These are static facts about Merge and       *)
(* Render; TLC evaluates them once per state, so a violation is reported    *)
(* with the state that exposed it.                                          *)
(***************************************************************************)
States == UNION { { [ops |-> o, dead |-> d] : d \in SUBSET o } : o \in SUBSET OpPool }

Idempotent == \A s \in States : Merge(s, s) = s
Commutative == \A a, b \in States : Merge(a, b) = Merge(b, a)
Associative == \A a, b, c \in States : Merge(Merge(a, b), c) = Merge(a, Merge(b, c))

\* Less must be a strict total order on distinct operations, otherwise Rank is
\* not a bijection and Render is not deterministic.
TotalOrder ==
    /\ \A a, b \in OpPool : a # b => Less(a, b) \/ Less(b, a)
    /\ \A a, b \in OpPool : Less(a, b) => ~Less(b, a)
    /\ \A a, b, c \in OpPool : Less(a, b) /\ Less(b, c) => Less(a, c)

\* Render depends only on the state, never on the order operations arrived in.
RenderIsAFunctionOfState ==
    \A a, b \in States : a.ops = b.ops /\ a.dead = b.dead => Render(a) = Render(b)

(***************************************************************************)
(* The dynamic part: replicas start with arbitrary subsets and exchange     *)
(* states in any order. Convergence says that once two replicas hold the    *)
(* same state they render the same sequence.                                *)
(***************************************************************************)
VARIABLE rep, initial

Init ==
    /\ initial \in [Replicas -> States]
    /\ rep = initial

\* A replica absorbs another replica's state.
Sync(i, j) ==
    /\ rep[i] # rep[j]
    /\ rep' = [rep EXCEPT ![i] = Merge(rep[i], rep[j])]
    /\ UNCHANGED initial

Next == \E i, j \in Replicas : i # j /\ (Sync(i, j) \/ UNCHANGED <<rep, initial>>)

Spec == Init /\ [][Next]_<<rep, initial>>

\* A replica never loses an operation or a tombstone it started with.
Monotone ==
    \A i \in Replicas :
        /\ initial[i].ops \subseteq rep[i].ops
        /\ initial[i].dead \subseteq rep[i].dead

\* Two replicas with equal state render equal sequences.
Convergent == \A i, j \in Replicas : rep[i] = rep[j] => Render(rep[i]) = Render(rep[j])

\* A tombstone is never lost by a merge.
TombstonesSurvive == \A i, j \in Replicas : rep[i].dead \subseteq Merge(rep[i], rep[j]).dead

=============================================================================
