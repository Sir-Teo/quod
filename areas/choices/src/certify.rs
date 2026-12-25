//! The checks behind the words "nothing is better". Each takes the question, the answer and the reason, and none knows how
//! the answer was found. No answer leaves this area as the best one without a yes from here.
use quod_num::Rat;

/// `a.x >= b`, or `a.x == b`, with x free to be anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub a: Vec<Rat>,
    pub b: Rat,
    pub equal: bool,
}
pub fn dot(a: &[Rat], b: &[Rat]) -> Rat {
    a.iter().zip(b).filter(|(x, y)| !x.is_zero() && !y.is_zero()).fold(Rat::zero(), |s, (x, y)| &s + &(x * y))
}
pub fn holds(rows: &[Row], x: &[Rat]) -> bool {
    rows.iter().all(|r| { let v = dot(&r.a, x); if r.equal { v == r.b } else { v >= r.b } })
}
/// The rows added up with these weights: one row that follows from them, if no inequality was turned round.
fn sum(rows: &[Row], y: &[Rat], n: usize) -> Option<(Vec<Rat>, Rat)> {
    if rows.len() != y.len() || rows.iter().zip(y).any(|(r, y)| !r.equal && y.is_neg()) {
        return None;
    }
    let at = |j: usize| rows.iter().zip(y).fold(Rat::zero(), |s, (r, y)| &s + &(&r.a[j] * y));
    Some(((0..n).map(at).collect(), rows.iter().zip(y).fold(Rat::zero(), |s, (r, y)| &s + &(&r.b * y))))
}
/// `c.x >= bound` for every x that keeps the rows: the weighted sum of the rows says just that.
pub fn at_least(rows: &[Row], c: &[Rat], y: &[Rat], bound: &Rat) -> bool {
    sum(rows, y, c.len()).is_some_and(|(a, b)| a == c && b >= *bound)
}
/// No x keeps the rows: their weighted sum says that 0 is at least a number above 0.
pub fn contradict(rows: &[Row], y: &[Rat], n: usize) -> bool {
    sum(rows, y, n).is_some_and(|(a, b)| a.iter().all(Rat::is_zero) && !b.is_neg() && !b.is_zero())
}
/// From `x` one can go on in the direction `d` for ever, and `c.x` falls all the way.
pub fn endless(rows: &[Row], c: &[Rat], x: &[Rat], d: &[Rat]) -> bool {
    holds(rows, x) && dot(c, d).is_neg() && rows.iter().all(|r| { let v = dot(&r.a, d); if r.equal { v.is_zero() } else { !v.is_neg() } })
}
/// Each worker has one job, no job has two, and the prices of workers and jobs show that no plan is cheaper: no pair costs
/// less than its two prices, and the plan costs as much as all prices together.
pub fn assigned(cost: &[Vec<Rat>], job: &[usize], worker: &[Rat], place: &[Rat]) -> bool {
    let n = cost.len();
    let mut seen = vec![false; n];
    let once = job.len() == n && job.iter().all(|j| *j < n && !std::mem::replace(&mut seen[*j], true));
    let total = |v: &mut dyn Iterator<Item = &Rat>| v.fold(Rat::zero(), |s, x| &s + x);
    once && (0..n).all(|i| (0..n).all(|j| &worker[i] + &place[j] <= cost[i][j])) && total(&mut (0..n).map(|i| &cost[i][job[i]])) == total(&mut worker.iter().chain(place))
}
/// What `most[i][w]`, the most that the first i things bring with a weight up to w, has to keep so that it is no less than any
/// choice brings: leaving the next thing out and taking it are both covered. `chosen` then reaches the last number.
pub fn packed(weight: &[usize], value: &[Rat], most: &[Vec<Rat>], chosen: &[usize]) -> bool {
    let (n, w) = (weight.len(), most[0].len() - 1);
    let covers = (0..n).all(|i| (0..=w).all(|k| most[i + 1][k] >= most[i][k] && (k < weight[i] || most[i + 1][k] >= &most[i][k - weight[i]] + &value[i])));
    let begins = most[0].iter().all(|x| !x.is_neg());
    let mut c = chosen.to_vec();
    c.sort_unstable();
    c.dedup();
    covers && begins && c.len() == chosen.len() && chosen.iter().map(|k| weight[*k]).sum::<usize>() <= w && chosen.iter().fold(Rat::zero(), |s, k| &s + &value[*k]) == most[n][w]
}
/// `least[k]`, the least cost of at least k pieces, is no more than any purchase costs: one pack more is covered at every number.
pub fn bought(size: &[usize], price: &[Rat], least: &[Rat], count: &[usize]) -> bool {
    let n = least.len() - 1;
    least[0].is_zero() && (1..=n).all(|k| size.iter().zip(price).all(|(s, p)| least[k] <= &least[k.saturating_sub(*s)] + p))
        && size.iter().zip(count).map(|(s, c)| s * c).sum::<usize>() >= n
        && price.iter().zip(count).fold(Rat::zero(), |t, (p, c)| &t + &(p * &Rat::from(*c as i64))) == least[n]
}
/// Every point of time is in one of the talks that were left out or taken: so many moments that each talk has one of them
/// inside, and no more moments than talks were taken.
pub fn pierced(talks: &[(Rat, Rat)], chosen: &[usize], moments: &[Rat]) -> bool {
    let apart = chosen.windows(2).all(|w| talks[w[0]].1 <= talks[w[1]].0);
    apart && moments.len() <= chosen.len() && talks.iter().all(|t| moments.iter().any(|m| t.0 < *m && *m <= t.1))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn r(v: &[i64]) -> Vec<Rat> {
        v.iter().map(|x| Rat::from(*x)).collect()
    }
    /// Maximise 3x + 5y with x <= 4, 2y <= 12, 3x + 2y <= 18: 36 at (2, 6), by the weights 0, 3/2 and 1 of any textbook.
    #[test]
    fn a_wrong_best_is_not_accepted() {
        let row = |a: &[i64], b: i64| Row { a: r(a), b: b.into(), equal: false };
        let rows = [row(&[-1, 0], -4), row(&[0, -2], -12), row(&[-3, -2], -18), row(&[1, 0], 0), row(&[0, 1], 0)];
        let (c, y) = (r(&[-3, -5]), vec![Rat::zero(), Rat::frac(3, 2), Rat::one(), Rat::zero(), Rat::zero()]);
        assert!(holds(&rows, &r(&[2, 6])) && at_least(&rows, &c, &y, &(-36).into()));
        assert!(!at_least(&rows, &c, &y, &(-35).into()), "35 is not the best");
        assert!(!at_least(&rows, &c, &r(&[0, 3, 1, 0, 0]), &(-36).into()), "these weights prove nothing");
        assert!(!at_least(&rows, &c, &r(&[-3, 3, 1, 0, 0]), &(-36).into()), "an inequality was turned round");
        assert!(!holds(&rows, &r(&[4, 6])));
        let both = [row(&[1, 0], 5), row(&[0, 1], 3), row(&[-1, -1], -7)];
        assert!(contradict(&both, &r(&[1, 1, 1]), 2) && !contradict(&both, &r(&[1, 0, 1]), 2) && !contradict(&both[1..], &r(&[1, 1]), 2));
        assert!(endless(&rows[3..], &c, &r(&[0, 0]), &r(&[1, 0])) && !endless(&rows, &c, &r(&[0, 0]), &r(&[1, 0])));
    }
    #[test]
    fn a_wrong_plan_is_not_accepted() {
        let cost: Vec<Vec<Rat>> = [[4, 1, 3], [2, 0, 5], [3, 2, 2]].iter().map(|x| r(x)).collect();
        assert!(assigned(&cost, &[1, 0, 2], &r(&[1, 0, 0]), &r(&[2, 0, 2])));
        assert!(!assigned(&cost, &[0, 1, 2], &r(&[1, 0, 0]), &r(&[2, 0, 2])) && !assigned(&cost, &[1, 1, 2], &r(&[1, 0, 0]), &r(&[2, 0, 2])));
        // Weights 2, 3 and values 3, 4 with room for 4: the second
        let most: Vec<Vec<Rat>> = [[0, 0, 0, 0, 0], [0, 0, 3, 3, 3], [0, 0, 3, 4, 4]].iter().map(|x| r(x)).collect();
        assert!(packed(&[2, 3], &r(&[3, 4]), &most, &[1]) && !packed(&[2, 3], &r(&[3, 4]), &most, &[0]) && !packed(&[2, 3], &r(&[3, 4]), &most, &[0, 1]));
        assert!(bought(&[2, 5], &r(&[3, 6]), &r(&[0, 3, 3, 6, 6, 6]), &[0, 1]) && !bought(&[2, 5], &r(&[3, 6]), &r(&[0, 3, 3, 6, 6, 7]), &[0, 1]));
        let t: Vec<(Rat, Rat)> = [(9, 11), (10, 12), (11, 13)].iter().map(|t| (t.0.into(), t.1.into())).collect();
        assert!(pierced(&t, &[0, 2], &r(&[11, 13])) && !pierced(&t, &[0, 1], &r(&[11, 13])) && !pierced(&t, &[0], &r(&[11, 13])));
    }
}
