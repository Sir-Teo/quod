/-
The words, the axioms and the rules of `quod proof 1` in Lean 4, without Mathlib. This file is a judge for tests and no part of any product.

Assumed is one thing, at the very end of the first part: that there are real numbers, a complete ordered field
(`axiom R`, `axiom reals`). Everything else is proved: the complex numbers are pairs of real numbers, and each line of base.txt is
a theorem here with the name `ax_...`. `#print axioms` shows what a theorem rests on: these two, and the three of Lean's own logic
(propext, Classical.choice, Quot.sound).
-/

noncomputable section
namespace Quod

attribute [local instance] Lean.Grind.Semiring.natCast Lean.Grind.Ring.intCast

/-- What is supposed about the real numbers. (In Mathlib: the type ℝ has all of it.) -/
class Reals (A : Type) where
  zero : A
  one : A
  add : A → A → A
  mul : A → A → A
  neg : A → A
  lt : A → A → Prop
  add_assoc : ∀ x y z, add (add x y) z = add x (add y z)
  add_comm : ∀ x y, add x y = add y x
  add_zero : ∀ x, add x zero = x
  add_neg : ∀ x, add x (neg x) = zero
  mul_assoc : ∀ x y z, mul (mul x y) z = mul x (mul y z)
  mul_comm : ∀ x y, mul x y = mul y x
  mul_one : ∀ x, mul x one = x
  mul_add : ∀ x y z, mul x (add y z) = add (mul x y) (mul x z)
  inverse : ∀ x, x ≠ zero → ∃ y, mul x y = one
  zero_lt_one : lt zero one
  irrefl : ∀ x, ¬ lt x x
  trans : ∀ x y z, lt x y → lt y z → lt x z
  total : ∀ x y, lt x y ∨ x = y ∨ lt y x
  add_lt : ∀ x y z, lt x y → lt (add x z) (add y z)
  mul_pos : ∀ x y, lt zero x → lt zero y → lt zero (mul x y)
  complete : ∀ S : A → Prop, (∃ x, S x) → (∃ b, ∀ x, S x → lt x b ∨ x = b) →
    ∃ s, (∀ x, S x → lt x s ∨ x = s) ∧ ∀ b, (∀ x, S x → lt x b ∨ x = b) → lt s b ∨ s = b

axiom R : Type
axiom reals : Reals R
attribute [instance] reals

/- ---- a commutative ring from its bare laws, so that `grind` can multiply out in it -/

structure Laws (A : Type) where
  zero : A
  one : A
  add : A → A → A
  mul : A → A → A
  neg : A → A
  add_assoc : ∀ x y z, add (add x y) z = add x (add y z)
  add_comm : ∀ x y, add x y = add y x
  add_zero : ∀ x, add x zero = x
  add_neg : ∀ x, add x (neg x) = zero
  mul_assoc : ∀ x y z, mul (mul x y) z = mul x (mul y z)
  mul_comm : ∀ x y, mul x y = mul y x
  mul_one : ∀ x, mul x one = x
  mul_add : ∀ x y z, mul x (add y z) = add (mul x y) (mul x z)

namespace Laws
variable {A : Type} (L : Laws A)

def nat : Nat → A
  | 0 => L.zero
  | n + 1 => L.add (nat n) L.one

def int : Int → A
  | .ofNat n => L.nat n
  | .negSucc n => L.neg (L.nat (n + 1))

def pow (a : A) : Nat → A
  | 0 => L.nat 1
  | n + 1 => L.mul (pow a n) a

theorem nat_one : L.nat 1 = L.one := by
  show L.add L.zero L.one = L.one
  rw [L.add_comm, L.add_zero]

theorem cancel {x y z : A} (h : L.add x z = L.add y z) : x = y := by
  have h2 := congrArg (fun t => L.add t (L.neg z)) h
  simpa only [L.add_assoc, L.add_neg, L.add_zero] using h2

theorem mul_zero (x : A) : L.mul x L.zero = L.zero := by
  apply L.cancel (z := L.mul x L.zero)
  rw [← L.mul_add, L.add_zero, L.add_comm L.zero, L.add_zero]

theorem neg_unique {x y : A} (h : L.add x y = L.zero) : x = L.neg y := by
  apply L.cancel (z := y)
  rw [h, L.add_comm, L.add_neg]

theorem neg_mul (x y : A) : L.mul (L.neg x) y = L.neg (L.mul x y) := by
  apply L.neg_unique
  rw [L.mul_comm _ y, L.mul_comm x, ← L.mul_add, L.add_comm, L.add_neg, L.mul_zero]

theorem neg_neg (x : A) : L.neg (L.neg x) = x := (L.neg_unique (L.add_neg x)).symm

theorem neg_zero : L.neg L.zero = L.zero := (L.neg_unique (L.add_zero L.zero)).symm

theorem int_neg (i : Int) : L.int (-i) = L.neg (L.int i) := by
  match i with
  | .ofNat 0 => exact L.neg_zero.symm
  | .ofNat (n + 1) => rfl
  | .negSucc n => exact (L.neg_neg _).symm

@[implicit_reducible] def ring : Lean.Grind.CommRing A where
  add := L.add
  mul := L.mul
  neg := L.neg
  sub x y := L.add x (L.neg y)
  natCast := ⟨L.nat⟩
  ofNat n := ⟨L.nat n⟩
  intCast := ⟨L.int⟩
  npow := ⟨L.pow⟩
  nsmul := ⟨fun n a => L.mul (L.nat n) a⟩
  zsmul := ⟨fun i a => L.mul (L.int i) a⟩
  add_zero := L.add_zero
  add_comm := L.add_comm
  add_assoc := L.add_assoc
  mul_assoc := L.mul_assoc
  mul_one x := show L.mul x (L.nat 1) = x by rw [L.nat_one, L.mul_one]
  one_mul x := show L.mul (L.nat 1) x = x by rw [L.nat_one, L.mul_comm, L.mul_one]
  mul_zero := L.mul_zero
  right_distrib x y z := show L.mul (L.add x y) z = L.add (L.mul x z) (L.mul y z) by
    rw [L.mul_comm, L.mul_add, L.mul_comm z, L.mul_comm z]
  mul_comm := L.mul_comm
  left_distrib := L.mul_add
  zero_mul x := show L.mul L.zero x = L.zero by rw [L.mul_comm, L.mul_zero]
  pow_zero _ := rfl
  pow_succ _ _ := rfl
  ofNat_succ n := show L.add (L.nat n) L.one = L.add (L.nat n) (L.nat 1) by rw [L.nat_one]
  neg_add_cancel x := show L.add (L.neg x) x = L.zero by rw [L.add_comm, L.add_neg]
  sub_eq_add_neg _ _ := rfl
  neg_zsmul i a := show L.mul (L.int (-i)) a = L.neg (L.mul (L.int i) a) by rw [L.int_neg, L.neg_mul]
  intCast_neg := L.int_neg

end Laws

/- ---- the real numbers -/

def realLaws : Laws R := { reals with }
instance : Lean.Grind.CommRing R := realLaws.ring
instance : LT R := ⟨reals.lt⟩

theorem lt_irrefl (x : R) : ¬ x < x := reals.irrefl x
theorem lt_trans {x y z : R} : x < y → y < z → x < z := reals.trans x y z
theorem lt_total (x y : R) : x < y ∨ x = y ∨ y < x := reals.total x y
theorem add_lt {x y : R} (z : R) : x < y → x + z < y + z := reals.add_lt x y z
theorem mul_pos {x y : R} : (0 : R) < x → 0 < y → 0 < x * y := reals.mul_pos x y
theorem one_pos : (0 : R) < 1 := by
  have h : (1 : R) = reals.one := realLaws.nat_one
  rw [h]; exact reals.zero_lt_one
theorem real_inverse (x : R) (h : x ≠ 0) : ∃ y, x * y = 1 := by
  have h1 : (1 : R) = reals.one := realLaws.nat_one
  rw [h1]; exact reals.inverse x h
theorem add_pos {x y : R} (hx : 0 < x) (hy : 0 < y) : 0 < x + y := by
  have h := add_lt y hx
  rw [show (0 : R) + y = y by grind] at h
  exact lt_trans hy h
theorem sub_pos {x y : R} : 0 < y - x ↔ x < y := by
  constructor
  · intro h; have := add_lt x h; rwa [show (0 : R) + x = x by grind, show y - x + x = y by grind] at this
  · intro h; have := add_lt (-x) h; rwa [show x + -x = (0 : R) by grind, show y + -x = y - x by grind] at this
theorem square_pos {x : R} (h : x ≠ 0) : 0 < x * x := by
  rcases lt_total x 0 with l | l | l
  · have h1 : 0 < 0 - x := sub_pos.2 l
    have := mul_pos h1 h1
    rwa [show (0 - x) * (0 - x) = x * x by grind] at this
  · exact absurd l h
  · exact mul_pos l l
theorem nat_pos (n : Nat) : (0 : R) < ((n + 1 : Nat) : R) := by
  induction n with
  | zero => have h : ((1 : Nat) : R) = 1 := rfl
            rw [h]; exact one_pos
  | succ n ih => have h : ((n + 1 + 1 : Nat) : R) = ((n + 1 : Nat) : R) + 1 := by grind
                 rw [h]; exact add_pos ih one_pos

/- ---- the complex numbers -/

structure C where
  re : R
  im : R

theorem C.ext' {z w : C} (h1 : z.re = w.re) (h2 : z.im = w.im) : z = w := by
  cases z; cases w; cases h1; cases h2; rfl

def complexLaws : Laws C where
  zero := ⟨0, 0⟩
  one := ⟨1, 0⟩
  add z w := ⟨z.re + w.re, z.im + w.im⟩
  mul z w := ⟨z.re * w.re - z.im * w.im, z.re * w.im + z.im * w.re⟩
  neg z := ⟨-z.re, -z.im⟩
  add_assoc _ _ _ := C.ext' (by grind) (by grind)
  add_comm _ _ := C.ext' (by grind) (by grind)
  add_zero _ := C.ext' (by grind) (by grind)
  add_neg _ := C.ext' (by grind) (by grind)
  mul_assoc _ _ _ := C.ext' (by grind) (by grind)
  mul_comm _ _ := C.ext' (by grind) (by grind)
  mul_one _ := C.ext' (by grind) (by grind)
  mul_add _ _ _ := C.ext' (by grind) (by grind)

instance : Lean.Grind.CommRing C := complexLaws.ring
instance : Inhabited C := ⟨0⟩

/-- A real number as a complex one. -/
def of (r : R) : C := ⟨r, 0⟩

theorem zero_eq : (0 : C) = of 0 := rfl
theorem one_eq : (1 : C) = of 1 := complexLaws.nat_one
theorem of_inj {r s : R} (h : of r = of s) : r = s := congrArg C.re h
theorem of_add (r s : R) : of r + of s = of (r + s) := C.ext' rfl (show (0 : R) + 0 = 0 by grind)
theorem of_mul (r s : R) : of r * of s = of (r * s) :=
  C.ext' (show r * s - 0 * 0 = r * s by grind) (show r * 0 + 0 * s = (0 : R) by grind)
theorem of_neg (r : R) : -of r = of (-r) := C.ext' rfl (show -(0 : R) = 0 by grind)
theorem of_nat (n : Nat) : ((n : Nat) : C) = of ((n : Nat) : R) := by
  induction n with
  | zero => rfl
  | succ n ih =>
    have h1 : ((n + 1 : Nat) : C) = (n : C) + 1 := by grind
    have h2 : ((n + 1 : Nat) : R) = (n : R) + 1 := by grind
    rw [h1, h2, ih, one_eq, of_add]

theorem nat_ne {m n : Nat} (h : m < n) : (m : C) ≠ (n : C) := by
  intro e
  rw [of_nat, of_nat] at e
  have e := of_inj e
  obtain ⟨d, rfl⟩ : ∃ d, n = m + (d + 1) := ⟨n - m - 1, by omega⟩
  have p := nat_pos d
  have h : ((m + (d + 1) : Nat) : R) = (m : R) + ((d + 1 : Nat) : R) := by grind
  have z : ((d + 1 : Nat) : R) = 0 := by grind
  rw [z] at p
  exact lt_irrefl _ p

theorem nat_inj {m n : Nat} (h : (m : C) = (n : C)) : m = n := by
  rcases Nat.lt_trichotomy m n with l | l | l
  · exact absurd h (nat_ne l)
  · exact l
  · exact absurd h.symm (nat_ne l)

theorem inverse_exists (z : C) (h : z ≠ 0) : ∃ w, z * w = 1 := by
  have pos : z.re * z.re + z.im * z.im ≠ 0 := by
    intro e
    by_cases a : z.re = 0
    · by_cases b : z.im = 0
      · exact h (C.ext' a b)
      · have p := square_pos b
        rw [a] at e; rw [show z.im * z.im = 0 by grind] at p
        exact lt_irrefl _ p
    · by_cases b : z.im = 0
      · have p := square_pos a
        rw [b] at e; rw [show z.re * z.re = 0 by grind] at p
        exact lt_irrefl _ p
      · have p := add_pos (square_pos a) (square_pos b)
        rw [e] at p
        exact lt_irrefl _ p
  obtain ⟨d, hd⟩ := real_inverse _ pos
  refine ⟨⟨z.re * d, -(z.im * d)⟩, ?_⟩
  rw [one_eq]
  exact C.ext' (show z.re * (z.re * d) - z.im * -(z.im * d) = 1 by grind) (show z.re * -(z.im * d) + z.im * (z.re * d) = 0 by grind)

/- ---- the words of the core. `inv 0` is 0 here, as in Mathlib, and a power whose exponent is not natural is 0. Nothing may
rest on these two choices: Independent.lean. -/

open Classical in
def inv (z : C) : C := if h : ∃ w, z * w = 1 then h.choose else 0
open Classical in
def pow (z e : C) : C := if h : ∃ n : Nat, e = (n : C) then z ^ h.choose else 0
def i : C := ⟨0, 1⟩
def Pos (z : C) : Prop := ∃ r : R, 0 < r ∧ of r = z
def the {K : Type} [Nonempty K] (A : K → Prop) : K := Classical.epsilon A

/-- Written numbers. -/
def int (p : Int) : C := (p : C)
def frac (p : Int) (q : Nat) : C := (p : C) * inv (q : C)

/- the words with a definition, as base.txt defines them -/
def False : Prop := ∀ p : Prop, p
def not (p : Prop) : Prop := p → False
def and (p q : Prop) : Prop := ∀ r : Prop, (p → q → r) → r
def or (p q : Prop) : Prop := ∀ r : Prop, (p → r) → (q → r) → r
def some {K : Type} (A : K → Prop) : Prop := ∀ r : Prop, (∀ u, A u → r) → r
def Real (x : C) : Prop := or (x = int 0) (or (Pos x) (Pos (int (-1) * x)))
def lt (x y : C) : Prop := Pos (y + int (-1) * x)
def le (x y : C) : Prop := or (lt x y) (x = y)
def Nat (n : C) : Prop := ∀ P : C → Prop, P (int 0) → (∀ k, P k → P (k + int 1)) → P n

/- ---- the same words as Lean has them -/

theorem False_iff : False ↔ _root_.False := ⟨fun h => h _, fun h => h.elim⟩
theorem not_iff {p : Prop} : not p ↔ ¬ p := ⟨fun h hp => False_iff.1 (h hp), fun h hp => (h hp).elim⟩
theorem and_iff {p q : Prop} : and p q ↔ p ∧ q := ⟨fun h => h _ And.intro, fun h _ f => f h.1 h.2⟩
theorem or_iff {p q : Prop} : or p q ↔ p ∨ q := ⟨fun h => h _ Or.inl Or.inr, fun h _ f g => h.elim f g⟩
theorem some_iff {K : Type} {A : K → Prop} : some A ↔ ∃ u, A u := ⟨fun h => h _ fun u hu => ⟨u, hu⟩, fun ⟨u, hu⟩ _ f => f u hu⟩

theorem int_zero : int 0 = 0 := rfl
theorem int_one : int 1 = 1 := rfl
theorem int_nat (n : _root_.Nat) : int (n : Int) = (n : C) := rfl
theorem minus (x : C) : int (-1) * x = -x := by
  have h : int (-1) = -1 := by unfold int; grind
  rw [h]; grind

theorem Real_iff {z : C} : Real z ↔ ∃ r : R, of r = z := by
  unfold Real
  rw [or_iff, or_iff, minus]
  constructor
  · rintro (h | ⟨r, _, h⟩ | ⟨r, _, h⟩)
    · exact ⟨0, h.symm⟩
    · exact ⟨r, h⟩
    · exact ⟨-r, by rw [← of_neg, h]; grind⟩
  · rintro ⟨r, rfl⟩
    rcases lt_total r 0 with l | l | l
    · refine Or.inr (Or.inr ⟨-r, ?_, (of_neg r).symm⟩)
      have := sub_pos.2 l
      rwa [show (0 : R) - r = -r by grind] at this
    · exact Or.inl (by rw [l]; rfl)
    · exact Or.inr (Or.inl ⟨r, l, rfl⟩)

theorem lt_iff {r s : R} : lt (of r) (of s) ↔ r < s := by
  unfold lt
  rw [minus, of_neg, of_add]
  constructor
  · rintro ⟨t, ht, e⟩
    have e := of_inj e
    apply sub_pos.1; rw [show s - r = s + -r by grind, ← e]; exact ht
  · intro h
    exact ⟨s + -r, by rw [show s + -r = s - r by grind]; exact sub_pos.2 h, rfl⟩

theorem le_iff {r s : R} : le (of r) (of s) ↔ r < s ∨ r = s := by
  unfold le
  rw [or_iff, lt_iff]
  exact ⟨fun h => h.imp id of_inj, fun h => h.imp id (congrArg of)⟩

theorem Nat_iff {z : C} : Nat z ↔ ∃ n : _root_.Nat, z = (n : C) := by
  constructor
  · intro h
    apply h (fun z => ∃ n : _root_.Nat, z = (n : C)) ⟨0, rfl⟩
    rintro k ⟨n, rfl⟩
    exact ⟨n + 1, by rw [int_one]; grind⟩
  · rintro ⟨n, rfl⟩ P h0 hs
    induction n with
    | zero => exact h0
    | succ n ih =>
      have := hs _ ih
      rwa [int_one, show (n : C) + 1 = ((n + 1 : _root_.Nat) : C) by grind] at this

theorem inv_spec {z : C} (h : z ≠ 0) : z * inv z = 1 := by
  have e := inverse_exists z h
  unfold inv
  rw [dite_eq_left e]
  exact e.choose_spec

/-- A power with a natural exponent is the product of so many factors. -/
theorem pow_nat (z : C) (n : _root_.Nat) : pow z (n : C) = z ^ n := by
  have e : ∃ m : _root_.Nat, (n : C) = (m : C) := ⟨n, rfl⟩
  unfold pow
  rw [dite_eq_left e, ← nat_inj e.choose_spec]

theorem pow_int (z : C) (n : _root_.Nat) : pow z (int (n : Int)) = z ^ n := pow_nat z n

/- ---- the axioms of base.txt, letter by letter, as theorems -/

theorem ax_same : ∀ p q : Prop, (p → q) → (q → p) → p = q := fun _ _ f g => propext ⟨f, g⟩

theorem ax_choice {K : Type} [Nonempty K] : ∀ (A : K → Prop) (u : K), A u → A (the A) :=
  fun _ u h => Classical.epsilon_spec ⟨u, h⟩

theorem ax_either : ∀ p : Prop, or p (not p) := fun p => or_iff.2 ((Classical.em p).imp id not_iff.2)

theorem ax_inverse : ∀ z : C, not (z = int 0) → z * inv z = int 1 := fun _ h => inv_spec (not_iff.1 h)

theorem ax_pos_add : ∀ x y : C, Pos x → Pos y → Pos (x + y) := by
  rintro _ _ ⟨r, hr, rfl⟩ ⟨s, hs, rfl⟩
  exact ⟨r + s, add_pos hr hs, (of_add r s).symm⟩

theorem ax_pos_mul : ∀ x y : C, Pos x → Pos y → Pos (x * y) := by
  rintro _ _ ⟨r, hr, rfl⟩ ⟨s, hs, rfl⟩
  exact ⟨r * s, mul_pos hr hs, (of_mul r s).symm⟩

theorem ax_pos_zero : not (Pos (int 0)) := by
  rw [not_iff]
  rintro ⟨r, hr, e⟩
  rw [of_inj (s := 0) e] at hr
  exact lt_irrefl _ hr

theorem ax_real_add : ∀ x y : C, Real x → Real y → Real (x + y) := by
  intro x y hx hy
  obtain ⟨r, rfl⟩ := Real_iff.1 hx
  obtain ⟨s, rfl⟩ := Real_iff.1 hy
  exact Real_iff.2 ⟨r + s, (of_add r s).symm⟩

theorem ax_real_inv : ∀ x : C, not (x = int 0) → Real x → Real (inv x) := by
  intro x h0 hx
  have h0 := not_iff.1 h0
  obtain ⟨r, rfl⟩ := Real_iff.1 hx
  obtain ⟨s, hs⟩ := real_inverse r (fun e => h0 (by rw [e]; rfl))
  have h1 : of r * of s = 1 := by rw [of_mul, hs, one_eq]
  have h2 := inv_spec h0
  exact Real_iff.2 ⟨s, by grind⟩

theorem ax_complete : ∀ P : C → Prop, some (fun x => P x) → (∀ x, P x → Real x) →
    some (fun b => and (Real b) (∀ x, P x → le x b)) →
    some (fun s => and (Real s) (and (∀ x, P x → le x s) (∀ b, Real b → (∀ x, P x → le x b) → le s b))) := by
  intro P hx hr hb
  obtain ⟨x, hx⟩ := some_iff.1 hx
  obtain ⟨b, hb⟩ := some_iff.1 hb
  obtain ⟨hb, hu⟩ := and_iff.1 hb
  obtain ⟨b, rfl⟩ := Real_iff.1 hb
  obtain ⟨r, rfl⟩ := Real_iff.1 (hr _ hx)
  obtain ⟨s, h1, h2⟩ := reals.complete (fun r => P (of r)) ⟨r, hx⟩ ⟨b, fun x h => le_iff.1 (hu _ h)⟩
  refine some_iff.2 ⟨of s, and_iff.2 ⟨Real_iff.2 ⟨s, rfl⟩, and_iff.2 ⟨?_, ?_⟩⟩⟩
  · intro x h
    obtain ⟨t, rfl⟩ := Real_iff.1 (hr _ h)
    exact le_iff.2 (h1 t h)
  · intro c hc h
    obtain ⟨c, rfl⟩ := Real_iff.1 hc
    exact le_iff.2 (h2 c fun x hx => le_iff.1 (h _ hx))

theorem ax_i : i * i = int (-1) := by
  have h : int (-1) = -1 := by unfold int; grind
  rw [h, one_eq, of_neg]
  exact C.ext' (show (0 : R) * 0 - 1 * 1 = -1 by grind) (show (0 : R) * 1 + 1 * 0 = 0 by grind)

theorem ax_parts : ∀ z : C, some fun x => some fun y => and (Real x) (and (Real y) (z = x + i * y)) := by
  intro z
  refine some_iff.2 ⟨of z.re, some_iff.2 ⟨of z.im, and_iff.2 ⟨Real_iff.2 ⟨_, rfl⟩, and_iff.2 ⟨Real_iff.2 ⟨_, rfl⟩, ?_⟩⟩⟩⟩
  exact C.ext' (show z.re = z.re + (0 * z.im - 1 * 0) by grind) (show z.im = 0 + (0 * 0 + 1 * z.im) by grind)

theorem ax_power_0 : ∀ z : C, pow z (int 0) = int 1 := by
  intro z
  have h := pow_nat z 0
  rw [show ((0 : _root_.Nat) : C) = int 0 from rfl] at h
  rw [h, int_one]; grind

theorem ax_power_1 : ∀ z n : C, Nat n → pow z (n + int 1) = z * pow z n := by
  intro z n h
  obtain ⟨n, rfl⟩ := Nat_iff.1 h
  rw [int_one, show (n : C) + 1 = ((n + 1 : _root_.Nat) : C) by grind, pow_nat, pow_nat]
  grind

/- ---- the rules. `as`, `im`, `mp`, `ge` and `sp` are Lean's own functions, `rf` and `df` are `rfl`. The others: -/

theorem rw_ {K : Type} {s t : K} (P : K → Prop) (e : s = t) (h : P s) : P t := e ▸ h

theorem ab_ {K L : Type} {f g : K → L} (h : ∀ x, f x = g x) : f = g := funext h

theorem li_int (p : _root_.Nat) : Pos (int ((p + 1 : _root_.Nat) : Int)) :=
  ⟨((p + 1 : _root_.Nat) : R), nat_pos p, (of_nat _).symm⟩

/-- 1/q times q is 1. It lets `ri` treat fractions as letters with this property. -/
theorem unit_ (q : _root_.Nat) : ((q + 1 : _root_.Nat) : C) * inv ((q + 1 : _root_.Nat) : C) = 1 :=
  inv_spec fun h => absurd (nat_inj (m := q + 1) (n := 0) h) (by omega)

/-- 1/q = k (1/D) for D = k q. With one fraction in the place of all of them `grind` finds what it does not find otherwise. -/
theorem part_ {a b q k D : C} (h1 : q * a = 1) (h2 : D * b = 1) (h3 : D = k * q) : a = k * b := by grind

theorem li_frac (p q : _root_.Nat) : Pos (frac ((p + 1 : _root_.Nat) : Int) (q + 1)) := by
  obtain ⟨s, hs⟩ := real_inverse ((q + 1 : _root_.Nat) : R) (fun h => lt_irrefl 0 (by have := nat_pos q; rwa [h] at this))
  have pos : 0 < s := by
    rcases lt_total 0 s with l | l | l
    · exact l
    · rw [← l] at hs
      exact absurd one_pos (by rw [← hs, show ((q + 1 : _root_.Nat) : R) * 0 = 0 by grind]; exact lt_irrefl _)
    · have := mul_pos (nat_pos q) (sub_pos.2 l)
      rw [show ((q + 1 : _root_.Nat) : R) * (0 - s) = 0 - ((q + 1 : _root_.Nat) : R) * s by grind, hs] at this
      exact absurd (lt_trans one_pos (sub_pos.1 this)) (lt_irrefl _)
  refine ⟨((p + 1 : _root_.Nat) : R) * s, mul_pos (nat_pos p) pos, ?_⟩
  have h1 := unit_ q
  have h2 : ((q + 1 : _root_.Nat) : C) * of s = 1 := by rw [of_nat, of_mul, hs, one_eq]
  have h3 : inv ((q + 1 : _root_.Nat) : C) = of s := by grind
  unfold frac
  rw [h3, ← of_mul, ← of_nat]
  rfl

end Quod
