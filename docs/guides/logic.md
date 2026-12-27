# Logic and sets

For pupils and students who meet *and*, *or* and *not* as signs, and for everybody who wants to know whether an argument holds. Sets are here as well, because they obey the same laws.

## Truth tables

```ask
truth table for p and (q or not r)
```

Letters are statements. Join them with words or signs: `and`, `or`, `not`, `xor`, `implies` or `->`, `iff` or `<->`, and also `∧ ∨ ¬ → ↔ ⊕`. *Or* means *one or both*. In a truth table you can also write `ab + c'` as people do for switches. Elsewhere `x + x` is a sum and not *x or x*.

- TruthTable
- TrueCases
- BooleanTable
- BooleanVariables

## Always, sometimes, never

```ask
is (p implies q) or (q implies p) always true
```

If the answer is no, you get the case that shows it.

- StatementStatus
- AlwaysTrue
- NeverTrue
- SometimesTrue
- SameStatement
- TautologyQ
- SatisfiableQ
- SatisfiabilityInstances

With up to 12 letters every case is looked at. With more a search is made. When it finds no case, it writes down its reasons, and a second piece of code reads them before you get the answer.

## Does it follow?

```ask
p -> q, q therefore p
```

```ask
what is modus ponens
```

- ArgumentCheck
- LogicLaw
- NegateStatement
- Converse
- InverseStatement
- Contrapositive

These also take sentences:

```ask
contrapositive of if it rains, then the ground is wet
```

## Write it another way

```ask
simplify not (p and q)
```

```ask
cnf of (p and q) or r
```

Before a result is given, it is compared with your statement in every case.

- SimplifyStatement
- BooleanMinimize
- BooleanConvert
- ConjunctiveForm
- DisjunctiveForm
- KarnaughMap
- BooleanFunction
- BooleanMinterms

## Sets

Say what is in them, then ask.

```ask
A = {1,2,3}, B = {2,3,4}, C = {3,5}: A ∩ (B ∪ C)
```

```ask
venn diagram of (A union B) minus C
```

A complement needs a set of everything: `U = {1,...,10}, A = {2,4,6}, complement of A`.

- CombineSets
- CompareSets
- VennDiagram
- RelationProperties

## How many are in both?

```ask
In a class of 30 students, 18 play football, 15 play tennis and 10 play both. How many play neither?
```

If the numbers do not settle the answer, you are told the least and the most it can be. If they go against each other, you are told that.

- CountSets
- SetParts
- VennCounts

## For all, there is

```ask
for all n from 1 to 10, n^2 + n + 11 is prime
```

Every value in the set is tried. For statements about all numbers see [Proofs](guide:proving).

- QuantifierCheck

## Not there yet

- Statements in whole sentences are only turned round, not checked.
- Venn diagrams are drawn for up to three sets.
- A drawing of the gates that work out a statement.
