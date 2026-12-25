//! Whole numbers of any length, for multiplying out. Written as at school, with "digits" from 0 to 2^32 - 1.
//! Results rest on adding, taking away and multiplying alone: a division is always multiplied out again.
use std::cmp::Ordering;

/// 0, 1, 2, ...: the smallest digit first, and no 0 at the end
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Natural(Vec<u32>);

impl Natural {
    pub fn from(n: u32) -> Natural { Natural(vec![n]).trimmed() }

    fn trimmed(mut self) -> Natural {
        while self.0.last() == Some(&0) { self.0.pop(); }
        self
    }

    /// From decimal digits
    pub fn read(digits: &str) -> Natural {
        let mut n = Natural(Vec::new());
        for nine in digits.as_bytes().chunks(9) {
            // n becomes n * 10^9 + the next nine digits (or fewer at the end)
            let mut carry = nine.iter().fold(0, |a, b| a * 10 + (b - b'0') as u64);
            for digit in &mut n.0 {
                carry += *digit as u64 * 10u64.pow(nine.len() as u32);
                *digit = carry as u32;
                carry >>= 32;
            }
            n.0.push(carry as u32);
            n = n.trimmed();
        }
        n
    }

    pub fn is_zero(&self) -> bool { self.0.is_empty() }

    pub fn is_one(&self) -> bool { self.0 == [1] }

    /// The number of its digits in base 2, for 0 none
    pub fn bits(&self) -> u64 { self.0.last().map_or(0, |top| self.0.len() as u64 * 32 - top.leading_zeros() as u64) }

    pub fn compare(&self, other: &Natural) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }

    pub fn add(&self, other: &Natural) -> Natural {
        let mut carry = 0;
        let mut sum = Vec::with_capacity(self.0.len().max(other.0.len()) + 1);
        for n in 0..self.0.len().max(other.0.len()) {
            carry += self.digit(n) + other.digit(n);
            sum.push(carry as u32);
            carry >>= 32;
        }
        sum.push(carry as u32);
        Natural(sum).trimmed()
    }

    /// `self - other`, for an `other` that is not larger
    pub fn take(&self, other: &Natural) -> Natural {
        let mut borrow = 0;
        let mut rest = Vec::with_capacity(self.0.len());
        for n in 0..self.0.len() {
            let d = self.digit(n) as i64 - other.digit(n) as i64 - borrow;
            rest.push(d as u32);
            borrow = (d < 0) as i64;
        }
        assert!(borrow == 0 && other.0.len() <= self.0.len(), "a larger number is taken away");
        Natural(rest).trimmed()
    }

    pub fn mul(&self, other: &Natural) -> Natural {
        let mut product = vec![0; self.0.len() + other.0.len()];
        for (n, a) in self.0.iter().enumerate() {
            let mut carry = 0;
            for (m, b) in other.0.iter().enumerate() {
                carry += product[n + m] as u64 + *a as u64 * *b as u64;
                product[n + m] = carry as u32;
                carry >>= 32;
            }
            product[n + other.0.len()] = carry as u32;
        }
        Natural(product).trimmed()
    }

    fn digit(&self, n: usize) -> u64 { self.0.get(n).copied().unwrap_or(0) as u64 }

    /// How often `by` goes into this, and what is left
    fn divide(&self, by: &Natural) -> (Natural, Natural) {
        let top = by.0.len().checked_sub(1).expect("nobody divides by 0");
        // The highest digits that are too few to divide are the first rest. Then one digit after the other joins it
        let split = self.0.len().saturating_sub(top);
        let mut quotient = vec![0; split];
        let mut rest = Natural(self.0[split..].to_vec());
        for n in (0..split).rev() {
            rest.0.insert(0, self.0[n]);
            rest = rest.trimmed();
            // The three highest digits by the two highest: this is the next digit, or up to two too much
            let high = |k: usize| if k <= top { rest.digit(top - k) as u128 } else { 0 };
            let three = (rest.digit(top + 1) as u128) << 64 | high(0) << 32 | high(1);
            let two = (by.digit(top) as u128) << 32 | if top > 0 { by.digit(top - 1) as u128 } else { 0 };
            let mut digit = (three / two).min(u32::MAX as u128) as u32;
            let mut part = by.mul(&Natural::from(digit));
            while part.compare(&rest) == Ordering::Greater {
                digit -= 1;
                part = part.take(by);
            }
            rest = rest.take(&part);
            quotient[n] = digit;
        }
        (Natural(quotient).trimmed(), rest)
    }

    /// `self / by`, which must come out even
    pub fn exactly(&self, by: &Natural) -> Natural {
        let quotient = self.divide(by).0;
        assert!(quotient.mul(by) == *self, "the division does not come out even");
        quotient
    }

    /// The largest number that divides both, by Euclid
    pub fn common(&self, other: &Natural) -> Natural {
        let (mut a, mut b) = (self.clone(), other.clone());
        while !b.is_zero() {
            let rest = a.divide(&b).1;
            a = std::mem::replace(&mut b, rest);
        }
        a
    }
}

/// A whole number with its sign. 0 is not negative
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Whole {
    pub negative: bool,
    pub size: Natural,
}

impl Whole {
    pub fn new(negative: bool, size: Natural) -> Whole { Whole { negative: negative && !size.is_zero(), size } }

    pub fn add(&self, other: &Whole) -> Whole {
        if self.negative == other.negative { return Whole::new(self.negative, self.size.add(&other.size)); }
        match self.size.compare(&other.size) {
            Ordering::Less => Whole::new(other.negative, other.size.take(&self.size)),
            _ => Whole::new(self.negative, self.size.take(&other.size)),
        }
    }

    pub fn mul(&self, other: &Whole) -> Whole { Whole::new(self.negative != other.negative, self.size.mul(&other.size)) }
}

/// Reads the text of a written number, section 4: numerator and denominator. `None` if it is not written in the one right way
pub(crate) fn fraction(text: &str) -> Option<(Whole, Natural)> {
    let (negative, rest) = text.strip_prefix('-').map_or((false, text), |r| (true, r));
    let (up, down) = rest.split_once('/').map_or((rest, None), |(u, d)| (u, Some(d)));
    let whole = |s: &str| !s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit());
    if text == "0" { return Some((Whole::new(false, Natural::from(0)), Natural::from(1))); }
    if !whole(up) || down.is_some_and(|d| !whole(d) || d == "1") { return None; }
    let (up, down) = (Natural::read(up), Natural::read(down.unwrap_or("1")));
    (down.is_one() || up.common(&down).is_one()).then(|| (Whole::new(negative, up), down))
}
