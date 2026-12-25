/-
Why the first question of the door makes a statement independent of what 1/0 is: the claim of FORMAT.md, section 9, proved.

Expressions are data here (`Term`), and `asks` is the list of section 8, case by case. A `Reading` says what `inv`, `^` and `the`
mean; it may say anything as long as the axioms of base.txt that speak of them hold. The theorem at the end: if what the door asks for
is true in every reading, then the statement has the same truth value in every reading.

Two things are left out, both on purpose. A word of the file is a letter here, because the door opens every `def` first. And that
the rules are right in every reading is not shown again: judge.py runs them in one, and nothing there rests on the choice for 1/0.
-/
import Quod

noncomputable section
namespace Quod.Independent
open Classical
attribute [local instance] Lean.Grind.Semiring.natCast Lean.Grind.Ring.intCast

inductive Ty | num | bool | fn (a b : Ty)

@[reducible] def Ty.val : Ty → Type
  | .num => C
  | .bool => Prop
  | .fn a b => a.val → b.val

instance : (k : Ty) → Nonempty k.val
  | .num => ⟨(0 : C)⟩
  | .bool => ⟨True⟩
  | .fn _ b => match instNonemptyVal b with | ⟨v⟩ => ⟨fun _ => v⟩

/-- What the axioms leave open. `base.txt` says no more than this about the three words. -/
structure Reading where
  inv : C → C
  pow : C → C → C
  the : (k : Ty) → (k.val → Prop) → k.val
  inverse : ∀ z : C, not (z = int 0) → z * inv z = int 1
  real_inv : ∀ x : C, not (x = int 0) → Real x → Real (inv x)
  power_0 : ∀ z : C, pow z (int 0) = int 1
  power_1 : ∀ z n : C, Nat n → pow z (n + int 1) = z * pow z n
  choice : ∀ (k : Ty) (A : k.val → Prop) (u : k.val), A u → A (the k A)

/- ---- expressions. `Var` counts bound places and letters from the inside. A word that has all its things is a constructor of its own,
where the door looks at it; a word alone, or with too few things, is `word` (and `app`). -/

inductive Var : List Ty → Ty → Type
  | here {G k} : Var (k :: G) k
  | next {G k j} : Var G k → Var (j :: G) k

inductive Word : Ty → Type
  | imp : Word (.fn .bool (.fn .bool .bool))
  | and : Word (.fn .bool (.fn .bool .bool))
  | or : Word (.fn .bool (.fn .bool .bool))
  | not : Word (.fn .bool .bool)
  | false : Word .bool
  | eq (k : Ty) : Word (.fn k (.fn k .bool))
  | all (k : Ty) : Word (.fn (.fn k .bool) .bool)
  | some (k : Ty) : Word (.fn (.fn k .bool) .bool)
  | the (k : Ty) : Word (.fn (.fn k .bool) k)
  | plus : Word (.fn .num (.fn .num .num))
  | times : Word (.fn .num (.fn .num .num))
  | pow : Word (.fn .num (.fn .num .num))
  | inv : Word (.fn .num .num)
  | i : Word .num
  | pos : Word (.fn .num .bool)
  | real : Word (.fn .num .bool)
  | nat : Word (.fn .num .bool)
  | lt : Word (.fn .num (.fn .num .bool))
  | le : Word (.fn .num (.fn .num .bool))

inductive Term : List Ty → Ty → Type
  | var {G k} : Var G k → Term G k
  | num {G} (p : Int) (q : _root_.Nat) : Term G .num        -- p/(q + 1)
  | word {G k} : Word k → Term G k
  | app {G a b} : Term G (.fn a b) → Term G a → Term G b
  | lam {G b} (a : Ty) : Term (a :: G) b → Term G (.fn a b)
  | imp {G} : Term G .bool → Term G .bool → Term G .bool
  | and {G} : Term G .bool → Term G .bool → Term G .bool
  | or {G} : Term G .bool → Term G .bool → Term G .bool
  | all {G} (k : Ty) : Term G (.fn k .bool) → Term G .bool
  | some {G} (k : Ty) : Term G (.fn k .bool) → Term G .bool
  | the {G} (k : Ty) : Term G (.fn k .bool) → Term G k
  | inv {G} : Term G .num → Term G .num
  | less {G} (orEqual : Bool) : Term G .num → Term G .num → Term G .bool
  | pow {G} : Term G .num → Term G .num → Term G .num

/- ---- what they mean -/

def value (p : Int) (q : _root_.Nat) : C := if q = 0 then int p else frac p (q + 1)

def Env (G : List Ty) := ∀ k, Var G k → k.val

def Env.push {G k} (e : Env G) (v : k.val) : Env (k :: G)
  | _, .here => v
  | _, .next x => e _ x

def Word.den (M : Reading) : {k : Ty} → Word k → k.val
  | _, .imp => fun p q => p → q
  | _, .and => Quod.and
  | _, .or => Quod.or
  | _, .not => Quod.not
  | _, .false => Quod.False
  | _, .eq _ => fun x y => x = y
  | _, .all _ => fun A => ∀ u, A u
  | _, .some _ => fun A => Quod.some A
  | _, .the k => M.the k
  | _, .plus => fun x y => x + y
  | _, .times => fun x y => x * y
  | _, .pow => M.pow
  | _, .inv => M.inv
  | _, .i => Quod.i
  | _, .pos => Pos
  | _, .real => Real
  | _, .nat => Nat
  | _, .lt => Quod.lt
  | _, .le => Quod.le

def Term.den (M : Reading) : {G : List Ty} → {k : Ty} → Term G k → Env G → k.val
  | _, _, .var x, e => e _ x
  | _, _, .num p q, _ => value p q
  | _, _, .word w, _ => w.den M
  | _, _, .app f x, e => f.den M e (x.den M e)
  | _, _, .lam _ b, e => fun v => b.den M (e.push v)
  | _, _, .imp p q, e => p.den M e → q.den M e
  | _, _, .and p q, e => Quod.and (p.den M e) (q.den M e)
  | _, _, .or p q, e => Quod.or (p.den M e) (q.den M e)
  | _, _, .all _ f, e => ∀ u, f.den M e u
  | _, _, .some _ f, e => Quod.some (f.den M e)
  | _, _, .the k f, e => M.the k (f.den M e)
  | _, _, .inv t, e => M.inv (t.den M e)
  | _, _, .less b s t, e => if b then le (s.den M e) (t.den M e) else lt (s.den M e) (t.den M e)
  | _, _, .pow b n, e => M.pow (b.den M e) (n.den M e)

/- ---- an expression below one more function -/

abbrev Ren (G H : List Ty) := ∀ k, Var G k → Var H k

def Ren.under {G H} (r : Ren G H) (j : Ty) : Ren (j :: G) (j :: H)
  | _, .here => .here
  | _, .next x => .next (r _ x)

def Term.ren : {G H : List Ty} → {k : Ty} → Ren G H → Term G k → Term H k
  | _, _, _, r, .var x => .var (r _ x)
  | _, _, _, _, .num p q => .num p q
  | _, _, _, _, .word w => .word w
  | _, _, _, r, .app f x => .app (f.ren r) (x.ren r)
  | _, _, _, r, .lam a b => .lam a (b.ren (r.under a))
  | _, _, _, r, .imp p q => .imp (p.ren r) (q.ren r)
  | _, _, _, r, .and p q => .and (p.ren r) (q.ren r)
  | _, _, _, r, .or p q => .or (p.ren r) (q.ren r)
  | _, _, _, r, .all k f => .all k (f.ren r)
  | _, _, _, r, .some k f => .some k (f.ren r)
  | _, _, _, r, .the k f => .the k (f.ren r)
  | _, _, _, r, .inv t => .inv (t.ren r)
  | _, _, _, r, .less b s t => .less b (s.ren r) (t.ren r)
  | _, _, _, r, .pow b n => .pow (b.ren r) (n.ren r)

theorem den_ren (M : Reading) {G k} (t : Term G k) : ∀ {H} (r : Ren G H) (e : Env H) (d : Env G),
    (∀ k x, d k x = e k (r k x)) → (t.ren r).den M e = t.den M d := by
  induction t with
  | var x => intro H r e d h; exact (h _ x).symm
  | num p q => intros; rfl
  | word w => intros; rfl
  | app f x hf hx => intro H r e d h; simp only [Term.ren, Term.den, hf r e d h, hx r e d h]
  | lam a b hb =>
    intro H r e d h
    funext v
    refine hb (r.under a) (e.push v) (d.push v) ?_
    intro k x
    cases x with
    | here => rfl
    | next x => exact h _ x
  | imp p q hp hq | and p q hp hq | or p q hp hq => intro H r e d h; simp only [Term.ren, Term.den, hp r e d h, hq r e d h]
  | all k f hf | some k f hf | the k f hf => intro H r e d h; simp only [Term.ren, Term.den, hf r e d h]
  | inv t ht => intro H r e d h; simp only [Term.ren, Term.den, ht r e d h]
  | less b s t hs ht => intro H r e d h; simp only [Term.ren, Term.den, hs r e d h, ht r e d h]
  | pow b n hb hn => intro H r e d h; simp only [Term.ren, Term.den, hb r e d h, hn r e d h]

def Term.up {G k} (j : Ty) (t : Term G k) : Term (j :: G) k := t.ren fun _ x => .next x

theorem den_up (M : Reading) {G k j} (t : Term G k) (e : Env G) (v : j.val) : (t.up j).den M (e.push v) = t.den M e :=
  den_ren M t _ _ _ fun _ _ => rfl

/- ---- the list of section 8 -/

abbrev Form (G : List Ty) := Term G .bool

/-- The list so far, and the statements that are known. -/
structure St (G : List Ty) where
  out : List (Form G)
  known : List (Form G)

def ask {G} (p : Form G) (s : St G) : St G := if p ∈ s.known then s else ⟨s.out ++ [p], p :: s.known⟩
def quiet {G} (p : Form G) (s : St G) : St G := ⟨s.out ++ [p], s.known⟩

def join {G} : List (Form G) → Form G
  | [] => .imp (.word .false) (.word .false)      -- never used: nothing is asked then
  | [p] => p
  | p :: q :: l => .and p (join (q :: l))

def parts {G} : Form G → List (Form G)
  | .and p q => .and p q :: (parts p ++ parts q)
  | p => [p]

def isZero {G} (t : Term G .num) : Form G := .app (.app (.word (.eq .num)) t) (.num 0 0)
def neg {G} (p : Form G) : Form G := .app (.word .not) p

/-- "a written number other than 0" -/
def nonzero {G} : Term G .num → Bool
  | .num p _ => p != 0
  | _ => false

/-- "a written number" -/
def written {G} : Term G .num → Bool
  | .num _ _ => true
  | _ => false

/-- "a written whole number of at least 0" -/
def whole {G} : Term G .num → Option _root_.Nat
  | .num (.ofNat n) 0 => Option.some n
  | _ => none

def unique {G} (k : Ty) (f : Term G (.fn k .bool)) : Form G :=
  .all k (.lam k (.all k (.lam k (.imp (.app ((f.up k).up k) (.var (.next .here))) (.imp (.app ((f.up k).up k) (.var .here))
    (.app (.app (.word (.eq k)) (.var (.next .here))) (.var .here)))))))

def asks : {G : List Ty} → {k : Ty} → Term G k → St G → St G
  | _, _, .imp p q, s | _, _, .and p q, s =>                                                          -- 1
    let s := asks p s
    let l := (asks q ⟨[], s.known ++ parts p⟩).out
    if l = [] then s else quiet (.imp p (join l)) s
  | _, _, .or p q, s =>                                                                               -- 2
    let s := asks p s
    let l := (asks q ⟨[], s.known ++ [neg p]⟩).out
    if l = [] then s else quiet (.imp (neg p) (join l)) s
  | _, _, .all _ f, s | _, _, .some _ f, s => asks f s                                                -- 3
  | _, _, .inv t, s => let s := asks t s; if nonzero t then s else ask (neg (isZero t)) s             -- 4
  | _, _, .less _ a b, s =>                                                                           -- 5
    let s := asks b (asks a s)
    let s := if written a then s else ask (.app (.word .real) a) s
    if written b then s else ask (.app (.word .real) b) s
  | _, _, .pow b n, s =>                                                                              -- 6
    let s := asks b s
    match whole n with
    | Option.some 0 => if nonzero b then s else ask (neg (isZero b)) s
    | Option.some (_ + 1) => s
    | none => ask (.or (neg (isZero n)) (neg (isZero b))) (ask (.app (.word .nat) n) (asks n s))
  | _, _, .the k f, s => ask (unique k f) (ask (.some k f) (asks f s))                                -- 7
  | _, _, .lam a b, s =>                                                                              -- 8
    let l := (asks b ⟨[], s.known.map (Term.up a)⟩).out
    if l = [] then s else quiet (.all a (.lam a (join l))) s
  | _, _, .word w, s => match w with                                                                  -- 9 and 11
    | .inv | .lt | .le | .pow | .the _ => ask (.word .false) s
    | _ => s
  | _, _, .app f x, s => asks x (asks f s)                                                            -- 10
  | _, _, .var _, s | _, _, .num _ _, s => s                                                          -- 11

/- ---- the list only grows -/

theorem ask_mono {G} {p q : Form G} {s : St G} (h : p ∈ s.out) : p ∈ (ask q s).out := by
  unfold ask; split
  · exact h
  · exact List.mem_append_left _ h

theorem quiet_mono {G} {p q : Form G} {s : St G} (h : p ∈ s.out) : p ∈ (quiet q s).out := List.mem_append_left _ h

theorem asks_mono {G k} (t : Term G k) : ∀ (s : St G) (p : Form G), p ∈ s.out → p ∈ (asks t s).out := by
  induction t with
  | var x | num a b => intro s p h; exact h
  | word w => intro s p h; cases w <;> first | exact h | exact ask_mono h
  | app f x hf hx => intro s p h; exact hx _ _ (hf _ _ h)
  | lam a b hb => intro s p h; simp only [asks]; split; exact h; exact quiet_mono h
  | imp a b ha hb | and a b ha hb | or a b ha hb =>
    intro s p h; simp only [asks]; split; exact ha _ _ h; exact quiet_mono (ha _ _ h)
  | all k f hf | some k f hf => intro s p h; exact hf _ _ h
  | the k f hf => intro s p h; exact ask_mono (ask_mono (hf _ _ h))
  | inv t ht => intro s p h; simp only [asks]; split; exact ht _ _ h; exact ask_mono (ht _ _ h)
  | less b a c ha hc =>
    intro s p h
    have h := hc _ _ (ha _ _ h)
    simp only [asks]
    split <;> split <;> first | exact h | exact ask_mono h | exact ask_mono (ask_mono h)
  | pow b n hb hn =>
    intro s p h
    have h := hb _ _ h
    simp only [asks]
    split
    · split; exact h; exact ask_mono h
    · exact h
    · exact ask_mono (ask_mono (hn _ _ h))

/- ---- small facts about what is asked -/

section
variable (M N : Reading)

/-- p is true in both readings. -/
def Both {G} (e : Env G) (p : Form G) : Prop := p.den M e ∧ p.den N e
def Every {G} (e : Env G) (l : List (Form G)) : Prop := ∀ p ∈ l, Both M N e p

variable {M N}

theorem ask_spec {G} {e : Env G} {p : Form G} {s : St G} (hk : Every M N e s.known) (ho : Every M N e (ask p s).out) :
    Both M N e p ∧ Every M N e (ask p s).known := by
  unfold ask at ho ⊢
  split at ho <;> rename_i h
  · rw [ite_eq_left h]; exact ⟨hk _ h, hk⟩
  · rw [ite_eq_right h]
    have hp := ho p (List.mem_append_right _ (List.mem_singleton.2 rfl))
    refine ⟨hp, fun q hq => ?_⟩
    rcases List.mem_cons.1 hq with rfl | hq
    · exact hp
    · exact hk _ hq

theorem join_den (M : Reading) {G} (e : Env G) : ∀ l : List (Form G), (join l).den M e → ∀ p ∈ l, p.den M e
  | [], _, _, hp => absurd hp List.not_mem_nil
  | [q], h, p, hp => by rw [List.mem_singleton.1 hp]; exact h
  | q :: r :: l, h, p, hp => by
    have h := and_iff.1 h
    rcases List.mem_cons.1 hp with rfl | hp
    · exact h.1
    · exact join_den M e (r :: l) h.2 p hp

theorem parts_den (M : Reading) {G} (e : Env G) (p : Form G) : p.den M e → ∀ q ∈ parts p, q.den M e := by
  fun_induction parts p with
  | case1 a b ha hb =>
    intro h q hq
    have h2 := and_iff.1 h
    rcases List.mem_cons.1 hq with rfl | hq
    · exact h
    · exact (List.mem_append.1 hq).elim (ha h2.1 q) (hb h2.2 q)
  | case2 p => intro h q hq; rw [List.mem_singleton.1 hq]; exact h

theorem neg_den (M : Reading) {G} (e : Env G) (p : Form G) : (neg p).den M e ↔ ¬ p.den M e := not_iff
theorem isZero_den (M : Reading) {G} (e : Env G) (t : Term G .num) : (isZero t).den M e ↔ t.den M e = int 0 := Iff.rfl

theorem int_inj_zero {p : Int} (h : int p = 0) : p = 0 := by
  match p with
  | .ofNat n => exact congrArg Int.ofNat (nat_inj (m := n) (n := 0) h)
  | .negSucc n =>
    have h2 : ((n + 1 : _root_.Nat) : C) = 0 := by
      have h3 : int (Int.negSucc n) = -((n + 1 : _root_.Nat) : C) := rfl
      grind
    exact absurd (nat_inj (m := n + 1) (n := 0) h2) (by omega)

theorem nonzero_den (M : Reading) {G} (e : Env G) (t : Term G .num) (h : nonzero t = true) : t.den M e ≠ int 0 := by
  unfold nonzero at h
  split at h
  · rename_i p q
    intro z
    apply bne_iff_ne.1 h
    change value p q = int 0 at z
    unfold value at z
    split at z
    · exact int_inj_zero z
    · apply int_inj_zero
      have u := unit_ q
      have f : frac p (q + 1) = int p * Quod.inv ((q + 1 : _root_.Nat) : C) := rfl
      have zero : int 0 = 0 := rfl
      grind
  · exact absurd h Bool.false_ne_true

theorem whole_den (M : Reading) {G} (e : Env G) (t : Term G .num) (n : _root_.Nat) (h : whole t = Option.some n) : t.den M e = (n : C) := by
  unfold whole at h
  split at h
  · cases h; rfl
  · cases h

/-- By the axiom `inverse` there is no choice for the inverse of a number that is not 0. -/
theorem inv_same {z : C} (h : ¬ z = int 0) : M.inv z = N.inv z := by
  have h1 := M.inverse z (not_iff.2 h)
  have h2 := N.inverse z (not_iff.2 h)
  rw [int_one] at h1 h2
  grind

/-- By `power_0` and `power_1` there is none for a power with a natural exponent. -/
theorem pow_same (z : C) (n : _root_.Nat) : M.pow z (n : C) = N.pow z (n : C) := by
  induction n with
  | zero => exact (M.power_0 z).trans (N.power_0 z).symm
  | succ n ih =>
    have h : ((n + 1 : _root_.Nat) : C) = (n : C) + int 1 := by rw [int_one]; grind
    rw [h, M.power_1 z _ (Nat_iff.2 ⟨n, rfl⟩), N.power_1 z _ (Nat_iff.2 ⟨n, rfl⟩), ih]

theorem unique_den (M : Reading) {G k} (e : Env G) (f : Term G (.fn k .bool)) (h : (unique k f).den M e) (u v : k.val)
    (hu : f.den M e u) (hv : f.den M e v) : u = v := by
  have h := h u v
  change ((f.up k).up k).den M ((e.push u).push v) u → ((f.up k).up k).den M ((e.push u).push v) v → u = v at h
  rw [den_up, den_up] at h
  exact h hu hv

/-- By `choice` there is none for `the`, where there is exactly one. -/
theorem the_same {k : Ty} {A : k.val → Prop} (h : Quod.some A) (one : ∀ u v, A u → A v → u = v) : M.the k A = N.the k A := by
  obtain ⟨u, hu⟩ := some_iff.1 h
  exact one _ _ (M.choice k A u hu) (N.choice k A u hu)

/- ---- the lemma of section 9 -/

theorem same {G k} (t : Term G k) : ∀ (e : Env G) (s : St G), Every M N e s.known → Every M N e (asks t s).out →
    Every M N e (asks t s).known ∧ t.den M e = t.den N e := by
  -- cases 1 and 2: q behind a guard g that is known in q. The guard has one truth value; where it holds, q has too
  have guarded : ∀ {G} (q : Form G) (e : Env G) (s : St G) (g : Form G) (more : List (Form G)),
      (∀ (e : Env G) (s : St G), Every M N e s.known → Every M N e (asks q s).out →
        Every M N e (asks q s).known ∧ q.den M e = q.den N e) →
      Every M N e s.known → (Both M N e g → Every M N e more) →
      Every M N e (if (asks q ⟨[], s.known ++ more⟩).out = [] then s else quiet (.imp g (join (asks q ⟨[], s.known ++ more⟩).out)) s).out →
      Every M N e (if (asks q ⟨[], s.known ++ more⟩).out = [] then s else quiet (.imp g (join (asks q ⟨[], s.known ++ more⟩).out)) s).known ∧
        (Both M N e g → q.den M e = q.den N e) := by
    intro G q e s g more ih hk hm ho
    have known : Both M N e g → Every M N e (s.known ++ more) := fun hg p hp =>
      (List.mem_append.1 hp).elim (hk p) (hm hg p)
    split at ho <;> rename_i l
    · rw [ite_eq_left l]
      refine ⟨hk, fun hg => (ih e ⟨[], s.known ++ more⟩ (known hg) ?_).2⟩
      rw [l]; exact fun _ h => absurd h List.not_mem_nil
    · rw [ite_eq_right l]
      refine ⟨hk, fun hg => (ih e ⟨[], s.known ++ more⟩ (known hg) ?_).2⟩
      have a := ho _ (List.mem_append_right _ (List.mem_singleton.2 rfl))
      exact fun p hp => ⟨join_den M e _ (a.1 hg.1) p hp, join_den N e _ (a.2 hg.2) p hp⟩
  have first : ∀ {G} (p : Form G) (e : Env G) (s : St G) {c : Prop} [Decidable c] {r : Form G},
      Every M N e (if c then asks p s else quiet r (asks p s)).out → Every M N e (asks p s).out := by
    intro G p e s c _ r h q hq
    apply h; split
    · exact hq
    · exact quiet_mono hq
  induction t with
  | var x | num p q => intro e s hk _; exact ⟨hk, rfl⟩
  | word w =>
    intro e s hk ho
    cases w <;> first | exact ⟨hk, rfl⟩ | exact (False_iff.1 (ask_spec hk ho).1.1).elim
  | app f x hf hx =>
    intro e s hk ho
    have h1 := hf e s hk fun p hp => ho p (asks_mono x _ p hp)
    have h2 := hx e _ h1.1 ho
    exact ⟨h2.1, by simp only [Term.den]; rw [h1.2, h2.2]⟩
  | lam a b hb =>
    intro e s hk ho
    have known : ∀ v, Every M N (e.push v) (s.known.map (Term.up a)) := by
      intro v p hp
      obtain ⟨q, hq, rfl⟩ := List.mem_map.1 hp
      have := hk q hq
      exact ⟨(iff_of_eq (den_up M q e v)).2 this.1, (iff_of_eq (den_up N q e v)).2 this.2⟩
    simp only [asks] at ho ⊢
    split at ho <;> rename_i l
    · rw [ite_eq_left l]
      refine ⟨hk, funext fun v => (hb (e.push v) ⟨[], s.known.map (Term.up a)⟩ (known v) ?_).2⟩
      rw [l]; exact fun _ h => absurd h List.not_mem_nil
    · rw [ite_eq_right l]
      have h := ho _ (List.mem_append_right _ (List.mem_singleton.2 rfl))
      refine ⟨hk, funext fun v => (hb (e.push v) ⟨[], s.known.map (Term.up a)⟩ (known v) ?_).2⟩
      exact fun p hp => ⟨join_den M _ _ (h.1 v) p hp, join_den N _ _ (h.2 v) p hp⟩
  | imp p q hp hq =>
    intro e s hk ho
    have h1 := hp e s hk (first p e s ho)
    have h2 := guarded q e _ p (parts p) hq h1.1 (fun hg r hr => ⟨parts_den M e p hg.1 r hr, parts_den N e p hg.2 r hr⟩) ho
    refine ⟨h2.1, propext ?_⟩
    have eq : p.den M e ↔ p.den N e := iff_of_eq h1.2
    constructor
    · intro h x; exact (iff_of_eq (h2.2 ⟨eq.2 x, x⟩)).1 (h (eq.2 x))
    · intro h x; exact (iff_of_eq (h2.2 ⟨x, eq.1 x⟩)).2 (h (eq.1 x))
  | and p q hp hq =>
    intro e s hk ho
    have h1 := hp e s hk (first p e s ho)
    have h2 := guarded q e _ p (parts p) hq h1.1 (fun hg r hr => ⟨parts_den M e p hg.1 r hr, parts_den N e p hg.2 r hr⟩) ho
    refine ⟨h2.1, propext ?_⟩
    have eq : p.den M e ↔ p.den N e := iff_of_eq h1.2
    refine Iff.trans and_iff (Iff.trans ?_ and_iff.symm)
    constructor
    · rintro ⟨x, h⟩; exact ⟨eq.1 x, (iff_of_eq (h2.2 ⟨x, eq.1 x⟩)).1 h⟩
    · rintro ⟨x, h⟩; exact ⟨eq.2 x, (iff_of_eq (h2.2 ⟨eq.2 x, x⟩)).2 h⟩
  | or p q hp hq =>
    intro e s hk ho
    have h1 := hp e s hk (first p e s ho)
    have h2 := guarded q e _ (neg p) [neg p] hq h1.1 (fun hg r hr => by rw [List.mem_singleton.1 hr]; exact hg) ho
    refine ⟨h2.1, propext ?_⟩
    have eq : p.den M e ↔ p.den N e := iff_of_eq h1.2
    refine Iff.trans or_iff (Iff.trans ?_ or_iff.symm)
    by_cases x : p.den M e
    · exact ⟨fun _ => Or.inl (eq.1 x), fun _ => Or.inl x⟩
    · have y : ¬ p.den N e := fun y => x (eq.2 y)
      exact or_congr eq (iff_of_eq (h2.2 ⟨(neg_den M e p).2 x, (neg_den N e p).2 y⟩))
  | all k f hf | some k f hf =>
    intro e s hk ho
    have h := hf e s hk ho
    exact ⟨h.1, by simp only [Term.den]; rw [h.2]⟩
  | the k f hf =>
    intro e s hk ho
    have h1 := hf e s hk fun p hp => ho p (ask_mono (ask_mono hp))
    have h2 := ask_spec h1.1 fun p hp => ho p (ask_mono hp)
    have h3 := ask_spec h2.2 ho
    refine ⟨h3.2, ?_⟩
    change M.the k (f.den M e) = N.the k (f.den N e)
    rw [← h1.2]
    exact the_same h2.1.1 (unique_den M e f h3.1.1)
  | inv t ht =>
    intro e s hk ho
    simp only [asks] at ho ⊢
    have h1 := ht e s hk fun p hp => ho p (by split; exact hp; exact ask_mono hp)
    change _ ∧ M.inv (t.den M e) = N.inv (t.den N e)
    rw [← h1.2]
    split at ho <;> rename_i c
    · rw [ite_eq_left c]
      exact ⟨h1.1, inv_same (nonzero_den M e t c)⟩
    · rw [ite_eq_right c]
      have h2 := ask_spec h1.1 ho
      exact ⟨h2.2, inv_same ((neg_den M e _).1 h2.1.1)⟩
  | less b x y hx hy =>
    intro e s hk ho
    simp only [asks] at ho ⊢
    have ho1 : Every M N e (if written x then asks y (asks x s) else ask (.app (.word .real) x) (asks y (asks x s))).out :=
      fun p hp => ho p (by split; exact hp; exact ask_mono hp)
    have ho2 : Every M N e (asks y (asks x s)).out := fun p hp => ho1 p (by split; exact hp; exact ask_mono hp)
    have h1 := hx e s hk fun p hp => ho2 p (asks_mono y _ p hp)
    have h2 := hy e _ h1.1 ho2
    have h3 : Every M N e (if written x then asks y (asks x s) else ask (.app (.word .real) x) (asks y (asks x s))).known := by
      split at ho1 <;> rename_i c
      · rw [ite_eq_left c]; exact h2.1
      · rw [ite_eq_right c]; exact (ask_spec h2.1 ho1).2
    refine ⟨?_, by simp only [Term.den]; rw [h1.2, h2.2]⟩
    split at ho <;> rename_i c
    · rw [ite_eq_left c]; exact h3
    · rw [ite_eq_right c]; exact (ask_spec h3 ho).2
  | pow b n hb hn =>
    intro e s hk ho
    simp only [asks] at ho ⊢
    change _ ∧ M.pow (b.den M e) (n.den M e) = N.pow (b.den N e) (n.den N e)
    split at ho <;> rename_i w
    · have h1 := hb e s hk fun p hp => ho p (by split; exact hp; exact ask_mono hp)
      rw [← h1.2, whole_den M e n _ w, whole_den N e n _ w]
      refine ⟨?_, pow_same _ _⟩
      split at ho <;> rename_i c
      · rw [ite_eq_left c]; exact h1.1
      · rw [ite_eq_right c]; exact (ask_spec h1.1 ho).2
    · have h1 := hb e s hk ho
      rw [← h1.2, whole_den M e n _ w, whole_den N e n _ w]
      exact ⟨h1.1, pow_same _ _⟩
    · have ho2 := fun p hp => ho p (ask_mono (ask_mono hp))
      have h1 := hb e s hk fun p hp => ho2 p (asks_mono n _ p hp)
      have h2 := hn e _ h1.1 ho2
      have h3 := ask_spec h2.1 fun p hp => ho p (ask_mono hp)
      have h4 := ask_spec h3.2 ho
      obtain ⟨m, hm⟩ := Nat_iff.1 h3.1.1
      rw [← h1.2, ← h2.2, hm]
      exact ⟨h4.2, pow_same _ _⟩

end

/-- **The claim.** What the door asks for is proved without suppositions, so it is true in every reading. Then the statement has the
same truth value in every reading: it does not matter what 1/0 is. -/
theorem independent {G} (t : Form G) (means : ∀ (M : Reading) (e : Env G), ∀ p ∈ (asks t ⟨[], []⟩).out, p.den M e) (M N : Reading) (e : Env G) :
    t.den M e = t.den N e :=
  (same t e ⟨[], []⟩ (fun _ h => absurd h List.not_mem_nil) fun p hp => ⟨means M e p hp, means N e p hp⟩).2

/- ---- and the door is needed: here are two readings, and 1/0 = 0 holds in one of them only -/

def zero : Reading where
  inv := Quod.inv
  pow := Quod.pow
  the _ A := Quod.the A
  inverse := ax_inverse
  real_inv := ax_real_inv
  power_0 := ax_power_0
  power_1 := ax_power_1
  choice _ := ax_choice

def seven : Reading := { zero with
  inv := fun z => if z = int 0 then int 7 else Quod.inv z
  inverse := fun z h => by rw [ite_eq_right (not_iff.1 h)]; exact ax_inverse z h
  real_inv := fun z h r => by rw [ite_eq_right (not_iff.1 h)]; exact ax_real_inv z h r }

def oneOverZero : Form [] := isZero (.inv (.num 0 0))

theorem needed (e : Env []) : oneOverZero.den zero e ∧ ¬ oneOverZero.den seven e := by
  constructor
  · change Quod.inv (int 0) = int 0
    unfold Quod.inv
    rw [dite_eq_right]; · rfl
    rintro ⟨w, h⟩
    have h2 : (0 : C) = 1 := by rw [int_zero] at h; grind
    exact absurd (nat_inj (m := 0) (n := 1) h2) (by omega)
  · change ¬ (if int 0 = int 0 then int 7 else Quod.inv (int 0)) = int 0
    rw [ite_eq_left rfl]
    exact fun h => absurd (int_inj_zero h) (by omega)

#print axioms independent
#print axioms needed

end Quod.Independent
