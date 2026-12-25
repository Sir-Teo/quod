# The proof file, version 1

A proof file is plain text that holds a whole proof. A **checker** reads it, checks every step, and says in its own words what was proved. This text and `base.txt` beside it are meant to be enough to write a checker without seeing another one. If you find that you have to guess, that is a fault of this text: please mend it here.

A checker finds nothing, computes no decimals, asks no network and no clock. It answers in one of two ways: it says back all results of the file, or it refuses the file and names a line. A refusal is not a "no": the statement may still be true.

The version never changes its meaning. A better format gets another first line, and version 1 stays readable.

Contents: 1 text, 2 names, 3 kinds, 4 expressions, 5 lines, 6 rules, 7 multiplying out, 8 the door, 9 why the door asks for a meaning, 10 what is said back, 11 limits, 12 refusals, 13 what is not promised, 14 the files beside this one, 15 decisions.

## 1. Text

The file is a row of bytes. It is cut into lines at every byte 10. If it ends with byte 10, no further line begins there. Lines are counted from 1.

- **The first line** is exactly the 12 characters `quod proof 1`, without a space or a remark behind them.
- **The last line** that is read holds the word `end` alone (spaces and a remark are allowed beside it). Nothing may follow, not even an empty line. So a file that was cut off is noticed. Byte 10 after `end` may be missing.
- Between them stand the lines of section 5. A line without parts is skipped.
- Allowed are the bytes 32 to 126, everywhere, in remarks and labels too. Tab and carriage return are refused.

A line falls into **parts**, read from left to right:

- A space separates and means nothing else.
- `#` begins a remark, which goes to the end of the line. Inside a label it is an ordinary sign.
- `(` and `)` are parts of their own.
- `"` begins a label, which goes to the next `"` of the same line. There must be one.
- Every other row of signs up to the next space, bracket, `"`, `#` or end of line is one part.

Then `(` and the `)` that belongs to it join what stands between them into one part. Every bracket needs its partner in the same line and holds at least two parts. So `()` and `(x)` are refused.

## 2. Names

A name consists of the letters A to Z, a to z and the digits 0 to 9, begins with a letter, and has at most 40 signs. Large and small letters differ.

**A name is used once.** Letters, words, abbreviations and steps of a file share their names. The names of axioms are asked for only behind `ax`, so they are free for other use.

**Reserved** is `i` (`I` is free, for a moment of inertia), and in any mixture of large and small letters:

> for all there is with the if then and or not above real natural means number truth value function from to proved where about any alike shown refused quod proof letter word def let show can holds open end axiom base num bool fun some inv pos nat true false

These are the words of the sentences that are said back, the words of the core and the words of this format. Nothing that occurs in a sentence as an ordinary word can get another meaning.

**Alike.** The *shape* of a name: every `i`, `I` and `l` becomes `1`; every `o` and `O` becomes `0`; then every `rn` becomes `m`; then every `vv` becomes `w` (from left to right, without overlap). Two names are alike if their shapes are the same.

- A name of three signs or more is refused if its shape, in small letters, equals the shape, in small letters, of a reserved word that has three letters or more. So `rea1` and `fa1se` are refused, while `t0` and `l1` are allowed.
- Two names of one result that are alike are allowed (`l` for a length and `I` for a moment of inertia), but the reader is told (section 10).

## 3. Kinds

Every expression has one kind. A kind is `num` (any complex number), `bool` (a truth value, that is a statement) or `(-> A B)` (functions from A to B, where A and B are kinds). A function takes one thing at a time: `(-> num (-> num num))` takes a number and gives a function. There are no other kinds. Two kinds are the same if they are written the same, apart from spaces.

`base.txt` alone also uses the kind `any`. It stands for every kind, see `ax` and `df` in section 6.

## 4. Expressions

### What there is

- a **letter**, with its kind;
- a **word**, with its kind;
- a **number**: a fraction p/q, whole numbers among them. It is what stands written, never the result of a calculation;
- **applied**: `(A B)`, where A has the kind `(-> K L)` and B the kind K. It has the kind L;
- **`fun x B`**, where x is a letter of kind K and B an expression of kind L. It has the kind `(-> K L)`. The x in it is bound: only its places count, not its name.

### Always finished

Expressions are kept in a finished form. Wherever one of these two would arise, it is replaced at once:

- **Put in.** `(fun x B)` applied to V becomes B with V for x. Exactly, `put(B, x, V)` is: V if B is x; B itself if B is another letter, a word or a number; for `fun y C` it is `fun y put(C, x, V)`; for `(C D)` first C' = `put(C, x, V)`, then D' = `put(D, x, V)`, and then, if C' is `fun z E`, `put(E, z, D')`, otherwise `(C' D')`. A letter that is free in V must not be caught by a `fun` inside B: bound places and free letters are different things, whatever their names.
- **Shorten.** `fun x (A x)` becomes A if x does not occur in A. This too holds everywhere, also for what arises by putting in.

This always comes to an end, and the finished form does not depend on the order. **Two expressions are the same** if their finished forms are the same up to the names of bound letters. When this text says "the same", "is", or "equal to the statement", it means that and nothing more. `(+ 1 2)` and `3` are not the same expression, neither are `(/ 1 2)` and `1/2`. That they are equal numbers takes a step.

### The words of the core

| Word | Kind | Meaning |
|---|---|---|
| `=>` `&` `\|` | `(-> bool (-> bool bool))` | if ... then; and; or |
| `~` | `(-> bool bool)` | not |
| `False` | `bool` | the false statement |
| `=` | `(-> K (-> K bool))` for every kind K | equal |
| `all` `some` | `(-> (-> K bool) bool)` for every K | holds for all; for at least one |
| `the` | `(-> (-> K bool) K)` for every K | the one for which it holds |
| `+` `*` `^` | `(-> num (-> num num))` | sum, product, power |
| `inv` | `(-> num num)` | 1 divided by it |
| `i` | `num` | the root of -1 |
| `Pos` `Real` `Nat` | `(-> num bool)` | real and above 0; real; natural (0, 1, 2, ...) |
| `<` `<=` | `(-> num (-> num bool))` | less; less or equal |

`=`, `all`, `some` and `the` for two different kinds K are two different words.

### How they are written

A part that begins with a digit, or with `-` and a digit, is a **number**. It must be `0`, or a whole number without 0 in front, with or without `-`, or such a whole number (not 0), `/`, and a whole number above 1 without 0 in front, in lowest terms. So every number is written in one way: `1/2`, `-3/4`, `17`, and not `2/4`, `4/2`, `-0`, `007`, `0.5`, `1e5`. Numerator and denominator have at most 20,000 digits each.

Another part without brackets is the name of a letter, of a word of the file, of an abbreviation (then it stands for its expression), or one of the words `=> & | ~ False + * ^ inv i Pos Real Nat < <=`. Everything else is unknown, also a letter or word whose line comes later, and the name of a step. **An unknown word is never taken apart into letters.** `=`, `all`, `some`, `the`, `fun`, `-`, `/` cannot stand alone.

A part in brackets, by its first part:

| Written | Means |
|---|---|
| `(fun x E)` | `fun x E`. x is the name of a letter |
| `(all x E)` `(some x E)` `(the x E)` | `all`, `some`, `the` applied to `fun x E`; E is a statement |
| `(= A B)` | `=` applied to A, then to B; both have the same kind |
| `(= A)` | `=` applied to A alone, a function |
| `(- A)` | `(* -1 A)` |
| `(- A B)` | `(+ A (* -1 B))` |
| `(/ A B)` | `(* A (inv B))` |
| `(+ A B C ...)` `(* A B C ...)` | with three or more: `(+ (+ A B) C)` and so on, from the left |
| `(=> A B C ...)` `(& A B C ...)` `(\| A B C ...)` | with three or more: `(=> A (=> B C))` and so on, from the right |
| `(F A B ...)` in all other cases | F applied to A, the result to B, and so on. F is any expression |

**The name of a letter** is asked for behind `fun`, `all`, `some`, `the`, `ge`, `ab` and `where`. An abbreviation that stands for a letter is not its name, and is refused there with `LETTER`.

**A letter is not bound twice**, one inside the other: within `(all x E)` no `fun`, `all`, `some` or `the` that is written in the same line may bind x again. An abbreviation that was finished in an earlier line may hold any bound letters, since their names are gone. If an abbreviation has x as a free letter, `(all x ...)` around it binds that x too, just as if the expression stood there.

`(+ A)` is a function (the sum of A and something), `(- A)` is a number. `(& p)` is a function and not a statement, so it is refused wherever a statement is asked for.

## 5. Lines

| Line | Meaning |
|---|---|
| `letter NAME [KIND]` | from here on NAME is a letter of this kind. Without a kind: `num` |
| `word NAME KIND` | a word of the file about which nothing is known. The reader is told: `ABOUT` |
| `def NAME EXPRESSION` | a word of the file with a meaning. No free letter may stand in the expression. NAME is not known inside it. The reader is told the meaning: `WHERE` |
| `let NAME EXPRESSION` | an abbreviation for writing. Free letters are allowed. The reader never sees it |
| `NAME RULE ...` | a step, by one of the rules of section 6 |
| `NAME as EXPRESSION "LABEL"` | the same with a label. No other line may have one |
| `show STEP [means STEP] [can STEP] [holds THING ... [where LETTER VALUE ...]]` | a result, see section 8. A file has at least one, and may have several |
| `end` | the last line |

`letter`, `word`, `def`, `let`, `show`, `end` and `axiom` as first part always mean the kind of line, and `axiom` is refused: only `base.txt` has axioms.

**Label.** Between the marks stand 1 to 100 signs, no space at the beginning or end, no two spaces in a row. It is quoted to the reader as what *the file* calls a supposition. It decides nothing.

**Nothing is passed over in silence**, except remarks: a part that has no use at its place is a fault.

**`base.txt`** is read before the file. It is written in the same way, with these differences: the first line is `quod base 1`; it has lines `axiom NAME EXPRESSION`; it uses the kind `any`; and it may give a meaning to `False ~ & | some Real < <= Nat`. After it, its letters are forgotten, so their names are free. Its words are the words of the core and are never explained to the reader. A checker has `base.txt` built in; a file cannot choose another.

## 6. Rules

`G |- p` means: *p holds if everything in the set G holds*. Every step makes one such line. G is a set of statements, the **suppositions** of the step; the same statement counts once. Behind each step a checker also remembers which axioms it rests on: that of an `ax` step, and those of all steps it is made from.

| Rule | From | comes | allowed if |
|---|---|---|---|
| `as p` | nothing | p \|- p | p is a statement |
| `im p h` | h: G \|- q | G without p \|- (=> p q) | p is a statement. It need not be in G |
| `mp h k` | h: G \|- (=> p q), k: H \|- p | G and H \|- q | the two p are the same |
| `mp h k1 k2 ...` | | the same as `mp` with k1, then the result with k2, and so on | |
| `ge x h` | h: G \|- p | G \|- (all x p) | x is the name of a letter that is not free in any statement of G |
| `sp h t` | h: G \|- (all F) | G \|- (F t) | t has the kind that F takes |
| `sp h t1 t2 ...` | | the same with t1, then the result with t2, and so on | |
| `rf t` | nothing | \|- (= t t) | |
| `rw P e h` | e: G \|- (= s t), h: H \|- (P s) | G and H \|- (P t) | P has the kind (-> K bool), where K is the kind of s |
| `ab x h` | h: G \|- (= s t) | G \|- (= (fun x s) (fun x t)) | x as for `ge` |
| `ri s t` | nothing | \|- (= s t) | s and t are numbers in kind and give the same when multiplied out (section 7) |
| `li q` | nothing | \|- (Pos q) | q is a written number above 0 |
| `ax NAME [KIND]` | nothing | \|- the axiom | see below |
| `df WORD [KIND]` | nothing | \|- (= WORD its definition) | WORD has a definition, in `base.txt` or by a `def` of the file above |

- A line is one step, also with several k or t behind `mp` or `sp`. The results in between have to keep the limits, but only the last one is counted as a step and by its size.
- h, k, e are names of steps **above** this line. All else are expressions, except x, NAME, WORD and KIND.
- In `rw`, `(P s)` is finished as in section 4 and must be the same as the statement of h. The equation is used from left to right only. For the other direction: from `(= s t)` and `rf s` with `(fun u (= u s))` comes `(= t s)`.
- `(all F)`: a statement `(all P)` for a letter P counts as well, for it is the same as `(all x (P x))`.
- `ax` and `df`: if the kind `any` occurs in the axiom, the definition or the word, KIND must be given and takes its place everywhere. This is so for `choice` and `some`. Otherwise no KIND may be given.
- The word in the result of `df` stands alone, as in `(= ~ (fun p (=> p False)))`, and its meaning is not opened any further.

There is no other rule. Whoever wants to show that these rules are right has to show it for ten sentences.

## 7. Multiplying out

`ri s t` turns s and t into polynomials with fractions as coefficients and compares them. What is not a sum, a product, a written number or a power as below counts as a letter, called an **atom** here. Two atoms are the same atom if they are the same expression.

- a number: the constant polynomial (0 is the polynomial without terms);
- `(+ a b)`, `(* a b)`: sum and product of the polynomials of a and b;
- `(^ a n)` with a **written** whole number n from 0 to 1000: 1, multiplied n times by the polynomial of a. For n = 0 it is 1, whatever a is; a is multiplied out and paid for all the same;
- all else: one atom. So `(inv 2)`, `(inv x)`, `i`, `(f x)`, `(the x p)`, `(^ x 1/2)`, `(^ x k)`, `(^ x -1)` and `(^ x 1001)` are atoms, and nothing inside them is multiplied out.

Terms with the coefficient 0 vanish. The two are equal if they have the same terms with the same coefficients. `x * inv x = 1` and `i * i = -1` are therefore not found by `ri`, but come from axioms.

**Units.** Every sum and product costs units, so that nobody waits forever. For a polynomial P let n(P) be the number of its terms; w(P) the largest number of different atoms in one term (0 if there is none); b(P) the number of binary digits of the largest number that occurs when all coefficients are written over their least common denominator, this denominator among the numbers (for the polynomial 0 that is 1 binary digit).

- a product costs n(A) n(B) (1 + w(A) + w(B) + b(A) b(B)/4096), the last quotient rounded down;
- a sum costs (n(A) + n(B)) times the same bracket;
- a power is n products, the first of them being 1 times the polynomial of a;
- an expression that occurs several times in one `ri` step, on whichever side, is multiplied out and paid for once.

After each sum and product, b of the result is at most 70,000 and every exponent of an atom at most 1,000,000. The units of all `ri` steps of the file together are at most 20,000,000.

## 8. The door: `show`

A step is not shown to anybody before it has passed the door. Let `show c ...` name the step c: G |- r.

**The suppositions** p1, ..., pk are the statements of G, in the order of the lines in which they were first supposed by `as`. The label of a supposition is that of the first `as` with this statement; if that one has none, there is none. **The whole statement** is p1 => (p2 => ... (pk => r)).

### Does it always have a meaning?

*Opened* means: every word of the file with a `def` is replaced by its meaning, that meaning itself opened, and the result finished as in section 4. The words of `base.txt` stay.

Out of the opened whole statement the checker makes a list of statements, `asks(E, K)`. K is a set of statements that are already known, empty at first. Unless a copy is named, it is one set that grows while the list is made. *Ask p* means: if p is in K, do nothing; otherwise put p at the end of the list and into K. *Ask p quietly* means: put p at the end of the list, without looking at K or changing it. `join` of a list with one statement is that statement, otherwise `(& p1 (& p2 ...))`. `parts(p)` is the set of p and, if p is `(& a b)`, of parts(a) and parts(b).

The first case that fits counts. "With all its things" means that the word is applied to as many things as the table in section 4 says.

1. **`(=> p q)` or `(& p q)`**: asks(p, K), with K growing. Then L = asks(q, a copy of K together with parts(p)). If L is not empty, ask quietly `(=> p join(L))`.
2. **`(| p q)`**: the same with `(~ p)` in place of p for the second half: asks(p, K); L = asks(q, copy of K with `(~ p)`); ask quietly `(=> (~ p) join(L))`.
3. **`(all F)` or `(some F)`**: if F is `fun x B`, as in case 8 for F. Otherwise asks(F, K).
4. **`(inv t)`**: asks(t, K). Then, unless t is a written number other than 0, ask `(~ (= t 0))`.
5. **`(< s t)` or `(<= s t)`**: asks(s, K), asks(t, K); then ask `(Real s)` unless s is a written number; then ask `(Real t)` unless t is a written number.
6. **`(^ b e)`**: asks(b, K). If e is a written whole number of at least 0: for e = 0, unless b is a written number other than 0, ask `(~ (= b 0))`; for other e nothing more. If e is anything else: asks(e, K), ask `(Nat e)`, ask `(| (~ (= e 0)) (~ (= b 0)))`.
7. **`(the F)`**: as case 3 for F. Then ask `(some F)`. Then ask `(all u (all v (=> (F u) (=> (F v) (= u v)))))`, with new letters u and v.
8. **`fun x B`**: L = asks(B, copy of K), with a new letter for x. If L is not empty, ask quietly `(all x join(L))`.
9. **One of the words `inv`, `<`, `<=`, `^`, `the` with nothing behind it**: ask `False`. (`(< a)` comes here by way of case 10.)
10. **Applied, all other cases, `(A B)`**: asks(A, K), then asks(B, K).
11. A letter, a number, another word: nothing.

If the list is empty, `means` must not be there. Otherwise `means m` must be there; m must have no suppositions, and the statement of m, opened, must be the same as join of the list.

What is asked once need not be asked again, and what stands on the left of an *if*, *and*, *or* helps on the right, never the other way round. So `x is not 0 => x/x = 1` passes without a word; `x/x = 1` is refused; and `0 * (1/0) = 0`, which can be proved inside, never comes out.

### Can the condition hold?

A sentence "if p then r" is true and worthless if p can never hold. The checker therefore makes a statement that says that the condition can hold. Let r' be r with `all x` in front for every free letter x of r that is free in no supposition, the letter with the earliest line outermost. `cond(E)` is:

- for `(all F)`: C = cond((F y)) with a new letter y; if C is nothing, nothing, otherwise `(some y C)`;
- for `(=> p q)`: C = cond(q); if C is nothing, p, otherwise `(& p C)`;
- for all else: nothing.

If cond(r') is nothing, `can` must not be there. Otherwise `can k` **may** be there: then the statement of k must be the same as cond(r'), without opening words, and every supposition of k must be a supposition of c. Without `can` the result is not refused, but the reader is told that nobody showed it.

### Can the suppositions hold together?

From suppositions that contradict each other everything follows. So a file can give an example.

- `where` gives **values** to letters. Each letter is free in some supposition, stands there once, and gets an expression of its own kind.
- **Units** are the suppositions of the form `(Pos x)` for a letter x that has no value here. The example has to hold for every size of a unit.
- No letter is free in a value except the letters of units. So the order in which values are put in makes no difference to the result; for the limits of section 11 they are put in one after the other, in the order in which they stand behind `where`.
- If there is at least one unit, every value of the kind `num` must be a single product: a number, a letter, `(* a b)` or `(inv a)` of single products, or `(^ a n)` of a single product a and a written whole number n of at least 0. So a height of 10 metres and 2 seconds is no value. Neither is a multiple of `i`, which is a word and none of these. Values that are functions are not tested in this way.
- `holds` has one THING for each supposition that is not a unit, in their order: `open`, or the name of a step. The statement of the step must be the same as the supposition with all values put in, and all suppositions of the step must be units.

A supposition with `open`, and every supposition that is not a unit if `holds` is missing, is named to the reader as not shown. That is no reason to refuse, for nobody can give an example for the hypothesis of Riemann. `holds` is refused if every supposition is a unit, or if there is none.

## 9. Why the door asks for a meaning

**Claim.** If a statement has passed the first question of the door, its truth does not depend on what `inv 0` is, nor on powers without a natural exponent or 0 to the power 0, nor on `the` where there is not exactly one. So it means the same in Quod, in Mathematica and in Lean, where 1/0 = 0.

**What is compared.** Two readings M and N of the words. Both take the complex numbers for `num`, two truth values for `bool`, all functions for `(-> A B)`, and read `=> = all + * i Pos` and the letters and words of the file in the same way. They may differ in `inv`, `^` and `the`. In both all axioms hold. The rules are right in every such reading, so what is proved without suppositions is true in both.

**Lemma.** Let E be an expression in which all words of the file are opened. Let all statements in K, and all statements of asks(E, K), be true in M and in N, for given values of the free letters. Then E has the same value in M and in N.

**Proof**, by the size of E, along the cases of section 8. A statement that is not asked because it is in K is true all the same, so it may be used.

- *1.* p has the same value in both. If p is false, `(=> p q)` is true and `(& p q)` is false in both. If p is true, parts(p) are true, and `(=> p join(L))` makes L true in both. So q has the same value in both.
- *2.* In the same way, with p true as the simple case.
- *8.* For every value of x the list L is true in both, so B has the same value in both. Functions with the same values are the same function.
- *3.* F is the same function in both by 8 or by the lemma itself; and `all` and `some` are read alike, `some` because it is defined by `all` and `=>`.
- *4.* t has the same value in both, and it is not 0. By the axiom `inverse` the value of `inv t` is the one number whose product with t is 1.
- *5.* s and t have the same values; `<` and `<=` are defined by `Pos + * =`. (That s and t are real is not needed for this proof. It is asked because `i < 1` means nothing to a reader, and is not the same in other systems.)
- *6.* b and e have the same values. e is natural, so by `power_0` and `power_1` and induction the value of the power is the product of e factors b. (That 0 to the power 0 is asked for has the same reason as in 5: here it is 1, elsewhere it has no value.)
- *7.* F is the same function in both, and there is exactly one thing for which it is true. By `choice` that is the value of `(the F)` in both.
- *9.* `False` is asked, which is not true, so there is nothing to show.
- *10.* A and B have the same values, so A applied to B has.
- *11.* Letters, numbers and all words but `inv < <= ^ the` are read alike; `& | ~ False some Real Nat` are defined by words that are read alike.

For the whole statement K is empty, and `means` has proved join of the list for all values of the free letters, so it is true in M and N. Opening a word changes no value, since a `def` is an equation. That gives the claim.

The lemma and the claim are also proved in Lean, in `lean/Independent.lean`, along the same cases (`independent` there), with two readings beside it of which one says 1/0 = 0 and the other does not (`needed`). What stands there is the list as this section and section 8 describe it. That a checker really makes this list is another question; `second/door.py` tries it on random statements in a world of five numbers.

## 10. What is said back

If the whole file is accepted, the checker gives the results in the order of their `show` lines, with one empty line between two results and byte 10 behind every line. A file with a fault in any line gives nothing but the refusal. A result consists of these lines, in this order. The word in front is filled up with spaces to 8 signs.

| Line | When |
|---|---|
| `IF      ` S, and with a label six spaces and `(the file calls it "LABEL")` | for each supposition, in their order |
| `THEN    ` S | the statement r, if there are suppositions |
| `PROVED  ` S | the statement r, if there are none |
| `WHERE   NAME means ` S | for each word with a `def` that occurs in a supposition, in r, or in the meaning of another such word; in the order of their lines. S is the meaning as it was written, with the words of the file in it |
| `ABOUT   NAME: KIND. Nothing is known about it but what stands after IF` | for each `word` that occurs in the same places, in the order of their lines |
| `ANY     NAME, NAME, ...: KIND` | the free letters of the suppositions and of r, in the order of their lines, one line for each kind, the kinds in the order of their first letter |
| `ALIKE   NAME, NAME, ...: different names` | for each set of two or more names out of WHERE, ABOUT and ANY that have the same shape (section 2), names and sets in the order of their lines |
| `An example in which all of this holds: checked.` | there are suppositions, and none is open (so also if all of them are units) |
| `NOT SHOWN that this can hold together with the rest: ` S | for each open supposition |
| `The condition can hold: checked.` | `can` is there |
| `NOT SHOWN that the condition can ever hold.` | cond(r') is something, and `can` is not there |
| `  N steps; axioms: NAME, NAME, ...` | always. N is the number of steps in the lines above this `show` (always "steps", also for 1). The axioms are those behind all steps named in the `show` line, in the order of `base.txt`, or `none` |

The word PROVED never stands above a result with suppositions.

**Kinds** are said `number`, `truth value`, `function from A to B`; if A is itself a function, it stands in brackets: `function from (function from number to number) to number`.

**Expressions** are said by this table. The first row that fits counts. Each row has a rank. `[E]r` means: E is said, and put into round brackets if its rank is below r. S in the table above is `[E]0`.

| Expression | Said | Rank |
|---|---|---|
| a number, whole and at least 0 | its digits | 11 |
| another number | `-3`, `1/2`, `-3/4` | 6 |
| a function: `fun x B`, or one of the words of the core in section 4 with fewer things than it takes | `N -> [B]0`; see *names* | 0 |
| `(=> p q)` | `if [p]2 then [q]1` | 1 |
| `(\| p q)` | `[p]3 or [q]2` | 2 |
| `(& p q)` | `[p]4 and [q]3` | 3 |
| `(~ p)` | `not [p]5` | 4 |
| `(= a b)` `(< a b)` `(<= a b)` | `[a]6 = [b]6`, `<`, `<=` | 5 |
| `(Pos a)` `(Real a)` `(Nat a)` | `[a]6 is above 0`, `is real`, `is natural` | 5 |
| `(+ a (* -1 b))` | `[a]6 - [b]7` | 6 |
| `(+ a b)` | `[a]6 + [b]7` | 6 |
| `(* -1 b)` | `-[b]10` | 6 |
| `(* a (inv b))` | `[a]7/[b]8` | 7 |
| `(* a b)` | `[a]7 * [b]8` | 7 |
| `(inv b)` | `1/[b]8` | 7 |
| `(^ a b)` | `[a]10 ^ [b]9` | 9 |
| `(all F)` | `for all N: [B]0` | 0 |
| `(some F)` | `there is N with [B]0` | 0 |
| `(the F)` | `the N with [B]0` | 0 |
| a letter, a word of the file, `False`, `i`: alone, also if it is a function | its name | 11 |
| applied, all else: `(A B)` | `[A]11([B]0)` | 11 |

One space stands on each side of `-> or and = < <= + - * ^`, except that `-` as a sign and `/` have none.

**Names of bound letters.** The names that a file gave to them are not kept, so no two checkers can differ about them. Where a function is opened to be said (F or the function itself in the table; if it is not of the form `fun x B`, B is F applied to the new letter), its letter gets the first of these names that will do:

1. the letters of the file that have exactly this kind and whose lines stand above the `show`, in their order;
2. `x` for a number, `p` for a truth value, `f` for a function; then `x1`, `x2`, ... (`p1`, `f1`, ...).

A name will do if it is not alike (section 2) to a free letter of the suppositions or of r, to a word of the file (`word` or `def`) above the `show`, or to the name of a bound letter within whose reach it stands. N is the name, and for every kind but `num` one space and the kind in brackets: `for all p (truth value): p = p`. So whoever writes files declares the letters that a reader should see first.

Two different expressions can be said alike only in small things that make no difference to their value: `1/2` as a number and as 1 times the inverse of 2, `1/x` as `(inv x)` and as `(* 1 (inv x))`, `-3` as a number and as -1 times 3.

## 11. Limits

Limits belong to the format. They are counted in the same way by every checker, whatever it does inside. What exceeds one is refused with `LIMIT`.

| What | At most |
|---|---|
| signs of the file, counted before anything else (a fault in line 1) | 4,000,000 |
| signs of a name; of a label | 40; 100 |
| digits of a written numerator or denominator | 20,000 |
| open brackets at one place of a line | 2,000 |
| **size of a kind**: 1 for `num` and `bool`, 1 + A + B for `(-> A B)`. For every kind that is written and the kind of every expression that arises, also of `=`, `all`, `some`, `the` standing before their things | 200 |
| **depth of an expression**: 0 for a letter, word or number; for `(A B)` 1 + the larger depth; for `fun x B` 1 + the depth of B | 2,000 |
| **size of an expression**: 1 for a letter, word or number; for `(A B)` 1 + both sizes; for `fun x B` 1 + the size of B | 1,000,000 |
| suppositions of one step | 1,000 |
| **work** of the file, below | 100,000,000 |
| units of multiplying out, section 7 | 20,000,000 |
| exponent of an atom; binary digits in a polynomial, section 7 | 1,000,000; 70,000 |

Depth and size hold for every finished expression that arises, also in between, also in the door (but not for `fun x (A x)` before it is shortened, nor for `(fun x B)` applied to V before V is put in, for these are not finished): the results of putting in, the statements that are asked for, and all their parts. They are measured as if everything were written out. A sum or a product of n terms in one pair of brackets has at least the depth 2n - 2, because `(+ A B)` is `((+ A) B)` and A holds all terms before the last. So 1001 terms are the most, and a longer sum needs brackets inside. If an expression is kept once and used in many places, size and work are still counted for each place (store them beside it, and let them stop at a large number instead of overflowing 32 bits).

**Work.** It begins at 0 after `base.txt`, and is the sum of:

- the size of every expression that is written as a part of a `let`, a `def`, a rule or behind `where` (the whole part, not the parts in it);
- for every written `fun`, `all`, `some`, `the`: the size of the expression that it binds a letter in; for a step by `ge` or `ab`: the size of the statement of h;
- for every **putting in** `put(B, x, V)` by a written expression, `sp` or `rw`: the size of B, and in the same way the work of every further putting in to which it leads (the last case of `put` in section 4). In `rw` that is one for `(P s)` and one for `(P t)`, if P is a `fun`;
- for every step: the size of its statement;
- for every opening (section 8) of an expression: its size, and the work of every putting in to which it leads. Opened are the meaning at each `def`, once, and at each `show` the whole statement and the statement of `means`;
- for every `show`: the size of the opened whole statement times (1 + its depth).

Nothing else that the door does is counted. But no single putting in may take more work than the limit, whether it is counted or not. Otherwise the values of an example could keep a checker busy forever.

To test your counting, work and units for the files in `good/`:

| File | Work | Units | | File | Work | Units |
|---|---|---|---|---|---|---|
| binomial | 833 | 57 | | square | 5,150 | 25 |
| cubes | 3,863 | 377 | | squares | 977 | 44 |
| doubling | 132 | 8 | | sum | 2,780 | 94 |
| falling | 1,990 | 100 | | work | 5,212 | 184 |
| one | 2,440 | 38 | | quotient | 2,249 | 66 |
| product | 2,467 | 61 | | | | |

For `doubling` by hand: the parts `(+ x x)` and `(* 2 x)` have size 5 each, and their equation 13. `ab` costs 13, and its result `(= (fun x (+ x x)) (* 2))` 12, because `fun x (* 2 x)` is `(* 2)`. The door opens a statement of size 12 and depth 5: 12 + 12 times 6. Together 132. Units: the sum costs 2 (1 + 1 + 1), the product 1 (1 + 0 + 1).

## 12. Refusals

The checker reads line after line. The first line with a fault ends the reading, and the answer is one line:

`REFUSED in line N: REASON` and, if the checker likes, a space and an explanation in its own words.

N and the word PROVED or REFUSED are the same in every checker. If one line has several faults, any of their reasons is right.

| Reason | Fault |
|---|---|
| `FIRST` | the first line is not `quod proof 1` |
| `SIGN` | a byte that is not allowed |
| `LABEL` | a label without end, at a wrong place, or with spaces at a wrong place |
| `BRACKET` | a bracket without partner, or around fewer than two parts |
| `LINE` | not a line of section 5: wrong first part, wrong number or order of parts, other than two parts behind `fun`, `all`, `some` or `the`, a file's own axiom |
| `NAME` | not a name, reserved, or like a reserved word |
| `TAKEN` | the name is in use |
| `UNKNOWN` | a word, step, rule, axiom or definition that does not exist, or not yet |
| `NUMBER` | not a number as in section 4 |
| `KIND` | an unknown kind, kinds that do not fit, a wrong number of things behind `= - /`, a KIND missing or too much |
| `LETTER` | something else where the name of a letter must stand; a letter bound twice; a free letter in a definition |
| `SUPPOSED` | `ge` or `ab` for a letter that is free in a supposition |
| `FORM` | a step is not an *if*, a *for all*, an equation, as the rule needs it |
| `PREMISE` | `mp`: the premise is another statement |
| `PLACE` | `rw`: P with the left side is not the statement of h |
| `DIFFER` | `ri`: multiplied out, the two sides differ |
| `POSITIVE` | `li`: not a written number above 0 |
| `MEANING` | the first question of the door. A good checker says which statement is to be proved |
| `CONDITION` | `can` proves another statement, rests on something else, or there is no condition |
| `EXAMPLE` | the example does not fit |
| `NOTHING` | `end` without a `show` before it (in the line of `end`) |
| `END` | no `end` (in the last line of the file), or something behind it (in the line after `end`) |
| `LIMIT` | a limit of section 11 |

An empty file has one empty line: `REFUSED in line 1: FIRST`.

A checker must not stop in any other way, whatever the file holds. If it runs out of memory or time below the limits, it says so in other words than REFUSED, and that is a fault of the checker and no answer about the file.

## 13. What is not promised

- That the statement is the one you meant. The checker says what it has checked; compare it.
- That a supposition is true. A law of nature, a figure from a table, a condition that you gave stand after IF, and the checker knows no more about them.
- That a word of the file means what its name says. `def pi 3` is allowed, and the reader is told `WHERE   pi means 3`.
- That every condition is found that might never hold. The door looks for *if* behind *for all* and behind other *if*, and nowhere else: not inside a word with a `def`, not inside *and*, *or*, *not*, *there is*. The reader sees such a statement as it is, with `WHERE`.
- That an example is the case you have in mind. It shows only that the suppositions do not contradict each other.
- That units fit in functions. Values that are functions are not tested for it.
- That a refused statement is false.

## 14. The files beside this one

- `base.txt`: the definitions and axioms, with their meaning and the reason why they are true in Lean.
- `good/`: files that must be accepted. Beside each stands what has to be said back, letter by letter, as `NAME.said`.
- `false/`: files that must be refused. The first remark of each says in which line, with which reason, and why. It stands in the second line, because the first line is taken; only in `first-missing.proof` it stands in the first.
- `second/`: a checker in Python, written from this text alone, and its tests.
- `lean/`: every axiom of `base.txt` as a theorem of Lean, and a program that hands every step of a file to Lean. For tests; no checker needs it.
- `told/`: files that are accepted, but only with a warning or an explanation to the reader. A checker that leaves it out is wrong. With `.said` as above.

## 15. Decisions

A first trial of the format existed before this text. What it did without saying so, and what was changed, with the reasons:

1. **`end`** is new. Without it a file that was cut off between two results looked whole.
2. **Work, size and kinds have limits that do not depend on the checker.** The trial counted the different expressions that it kept, a number that another checker could not know. It had no limit for digits and exponents while multiplying out, so `((2^1000)^1000)^1000` ran forever, and none for functions that are applied to functions.
3. **Names of bound letters** came in the trial from whichever expression was made first in memory. Now they follow from the letters of the file.
4. **`can`** is new. The trial asked for an example only for what stood after IF. With `im` the same contradiction could be moved into the sentence, and `PROVED  if ... then 1 = 2` came without a warning.
5. **`open`** is new. In the trial an example for all suppositions but one could be given only by steps that rested on the missing one.
6. **The exponent in a value of an example** was not looked at: `metre ^ sec` passed as a product.
7. **Kinds are said with every bound letter that is not a number**, also in functions.
8. **One way to write a number**, no tabs, no `_` in names, no brackets around one thing, no label where it would be left out, no `means`, `can` or `holds` where nothing is asked. What has no use is refused and not passed over.
9. **`(word x p)`** was read by the trial as if `word` could bind a letter. It is unknown.
10. **A letter bound twice** in one line is refused. Logic allows it; readers stumble over it.
11. **The sign in front of a power** is said `-(x ^ 2)`, since `-x ^ 2` is read in two ways.
12. **The list of questions is flat.** In the trial brackets around *and* depended on the shape of the expression.
13. **Names that are alike** are refused only near a reserved word. Otherwise the reader is told, because `I` and `l` belong together in half of mechanics.
14. **The remark in `false/`** stands in the second line, since the first line of a proof file is fixed.
15. **Four sentences were added** while the first checker was written from this text, because it did not say: that an abbreviation is not the name of a letter; that `mp` and `sp` with several things are one step; that `i` is no part of a single product; how long a sum may be. No rule was changed.
16. **What the author of the second checker had to ask.** Whether `I` is reserved (it is not); in which order the values of an example are put in; what may stop a putting in that is not counted as work; whether an expression is measured before it is shortened; how a letter for a function is said when it stands alone. The answers stand in sections 2, 8, 10 and 11 now. None changes what a file means.
17. **The reason for `(all x y p)`** and other binders with a wrong number of parts was not said, and the two checkers gave two. It is `LINE`.
