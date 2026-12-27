//! What grows, hunts, piles up, waits, falls ill and gets stuck: six worlds of living things and of chance.
use crate::recipe::{canvas, dial, fig, legend, round_up, Graph, Rule, World};
use quod_area::draw::Picture;
use quod_area::Random;

const WIKI: &str = "Wikipedia, read on 26 December 2026";
fn percent(x: f64) -> String {
    fig((x * 1000.0).round() / 10.0) + " %"
}

// ---------- growth with a limit ----------
// Settings: start, growth, room. State: how many.
fn growth(p: &[f64], t: f64) -> Vec<f64> {
    vec![p[2] / (1.0 + (p[2] / p[0] - 1.0) * (-p[1] * t).exp())]
}
fn growth_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let top = round_up(1.08 * p[2].max(p[0]));
    let c = canvas(74.0, &format!("After {} years: {} live there", fig(t), fig(s[0].round())));
    let g = Graph { at: [14.0, 8.0, 83.0, 50.0], x: [0.0, ts[ts.len() - 1]], y: [0.0, top] };
    let c = g.frame(c, "years", "how many").line([g.place([0.0, p[2]]), g.place([g.x[1], p[2]])], "dim", 1.0);
    // Without a limit, as long as it is in the picture
    let free = |t: f64| p[0] * (p[1] * t).exp();
    let c = g.curve(c, ts.iter().map(|t| [*t, free(*t)]).take_while(|q| q[1] <= top), "series2", 1.2);
    let c = g.now(g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, s[0]]), "series1", 2.0), t, &[(s[0], "series1")]);
    legend(c, 64.5, &[("with a limit", "series1"), ("without", "series2")])
}
pub const POPULATION: World = World {
    name: "population", also: "a population|populations|population growth|logistic growth|growth of a population|bacteria|bacteria growth|bacterial growth|exponential growth|carrying capacity|logistic model|rabbits", title: "A population that grows up to a limit",
    dials: &[dial("time", "time in years", "", 0.0, 0.0, 30.0, 10), dial("start", "how many at the start", "", 10.0, 1.0, 1000.0, 1), dial("growth", "growth a year, as a share", "", 0.5, 0.0, 2.0, 100), dial("room", "for how many there is room", "", 1000.0, 10.0, 10000.0, 1)],
    rule: Rule::Formula(growth), names: &[("how many", ""), ("more in a year, at this moment", "")], tell: |p, _, s| vec![s[0], p[1] * s[0] * (1.0 - s[0] / p[2])], draw: growth_draw,
    laws: &[("n'[t] == r n[t] (1 - n[t]/K)", "Everyone has the same number of young ones, but the closer it gets to the limit K, the fewer of them live."), ("n[t] == K/(1 + (K/n0 - 1) Exp[-r t])", "The same as a formula for every time."), ("n[t] == n0 Exp[r t]", "Without a limit: exponential growth, the thin curve.")],
    limits: "There are no seasons, no ages, no illness and nobody who comes or goes, and the limit never changes. The number is taken as smooth, which is wrong for a few animals. No real population was measured for this.",
    kept: None, cite: WIKI,
};

// ---------- hunters and hunted ----------
// Settings: rabbits, foxes, births, hunting, deaths, young foxes of a rabbit. State: the logarithms, so that nothing falls below 0.
fn hunt_kept(p: &[f64], s: &[f64]) -> f64 {
    p[5] * s[0].exp() - p[4] * s[0] + p[3] * s[1].exp() - p[2] * s[1]
}
fn hunt_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let (x, y) = (s[0].exp(), s[1].exp());
    let most = |k: usize| all.iter().map(|s| s[k].exp()).fold(1.0, f64::max);
    let c = canvas(100.0, &format!("After {} years: {} rabbits and {} foxes", fig(t), fig(x.round()), fig(y.round())));
    let g = Graph { at: [12.0, 58.0, 85.0, 27.0], x: [0.0, ts[ts.len() - 1]], y: [0.0, round_up(most(0).max(most(1)))] };
    let c = g.frame(c, "years", "how many");
    let c = g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, s[0].exp()]), "series1", 1.8);
    let c = g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, s[1].exp()]), "series2", 1.8);
    let c = legend(g.now(c, t, &[(x, "series1"), (y, "series2")]), 90.0, &[("rabbits", "series1"), ("foxes", "series2")]);
    // The same as a way in the plane of both numbers
    let g = Graph { at: [12.0, 9.0, 85.0, 34.0], x: [0.0, round_up(most(0))], y: [0.0, round_up(most(1))] };
    let c = g.curve(g.frame(c, "rabbits", "foxes, against the number of rabbits"), all.iter().map(|s| [s[0].exp(), s[1].exp()]), "series3", 1.6);
    c.disc(g.place([p[4] / p[5], p[2] / p[3]]), 1.0, "dim").disc(g.place([x, y]), 1.6, "ink")
}
pub const HUNT: World = World {
    name: "predator and prey", also: "predators and prey|predator prey|predator-prey|prey and predator|predator prey model|predator-prey model|predator and prey model|lotka volterra|lotka-volterra|lotka volterra model|lotka-volterra model|foxes and rabbits|fox and rabbit|a fox and a rabbit|rabbit and fox|rabbits and foxes|foxes and hares|lynx and hare|lynx and hares|hares and lynx|wolves and sheep|rabbits and wolves|wolves and rabbits|rabbits and wolves population|foxes and rabbits population|sharks and fish|hunters and hunted", title: "Foxes and rabbits",
    dials: &[dial("time", "time in years", "", 0.0, 0.0, 20.0, 10), dial("prey", "rabbits at the start", "", 10.0, 1.0, 100.0, 1), dial("predators", "foxes at the start", "", 5.0, 1.0, 100.0, 1), dial("births", "births of rabbits a year, as a share", "", 1.0, 0.1, 3.0, 10), dial("hunting", "share of the rabbits that one fox eats a year", "", 0.1, 0.01, 0.5, 100), dial("deaths", "deaths of foxes a year, as a share", "", 1.5, 0.1, 3.0, 10), dial("feeding", "growth of the foxes for each rabbit there is", "", 0.075, 0.005, 0.5, 1000)],
    rule: Rule::Rates(|p| vec![p[0].ln(), p[1].ln()], |p, s, d| { d[0] = p[2] - p[3] * s[1].exp(); d[1] = p[5] * s[0].exp() - p[4] }, |p, s| 0.05 / (p[2] + p[4] + p[3] * s[1].exp() + p[5] * s[0].exp())),
    names: &[("prey", ""), ("predators", "")], tell: |_, _, s| vec![s[0].exp(), s[1].exp()], draw: hunt_draw,
    laws: &[("x'[t] == a x[t] - b x[t] y[t]", "The rabbits x have young ones, and the more foxes meet them, the more are eaten."), ("y'[t] == d x[t] y[t] - c y[t]", "The foxes y live on rabbits, and without them they die out."), ("x == c/d", "With so many rabbits and a/b foxes nothing changes. Everywhere else both numbers go round and round.")],
    limits: "The rabbits never run out of grass, the foxes eat nothing else and are never full, and nobody hides. The numbers can fall far below one animal and come back, where a real kind would have died out. The figures are made for the picture and were measured nowhere (Lotka 1920, Volterra 1926).",
    kept: Some(("a figure of both numbers, d x - c ln x + b y - a ln y", |p, v, _| { let k = hunt_kept(p, &v[0]); v.iter().map(|s| (hunt_kept(p, s) - k).abs()).fold(0.0, f64::max) / k.abs().max(1.0) })), cite: WIKI,
};

// ---------- coins ----------
// Settings: coins in one throw, the chance of heads, run. State: how many throws had 0, 1, 2 ... heads.
fn coins(p: &[f64], r: &mut Random, ts: &[f64]) -> Vec<Vec<f64>> {
    let n = p[0] as usize;
    let (mut c, mut done) = (vec![0.0; n + 1], 0u32);
    ts.iter().map(|t| {
        while done < *t as u32 { c[(0..n).filter(|_| r.unit() < p[1]).count()] += 1.0; done += 1 }
        c.clone()
    }).collect()
}
/// The chance of k heads in n throws, from the row of Pascal.
fn chances(n: usize, h: f64) -> Vec<f64> {
    (0..n).fold(vec![1.0], |v, _| (0..=v.len()).map(|k| (if k > 0 { v[k - 1] * h } else { 0.0 }) + v.get(k).map_or(0.0, |x| x * (1.0 - h))).collect())
}
fn coin_tell(p: &[f64], _: f64, s: &[f64]) -> Vec<f64> {
    let all: f64 = s.iter().sum();
    vec![all, s.iter().enumerate().map(|(k, x)| k as f64 * x).sum::<f64>() / all.max(1.0), p[0] * p[1]]
}
fn coin_draw(p: &[f64], t: f64, s: &[f64], _: &[f64], _: &[Vec<f64>]) -> Picture {
    let (n, v, want) = (p[0] as usize, coin_tell(p, t, s), chances(p[0] as usize, p[1]));
    let most = want.iter().copied().fold(0.0, f64::max);
    let top = round_up((1.15 * most * v[0]).max(s.iter().copied().fold(1.0, f64::max)));
    let head = format!("{} throws of {} {}: {} heads on average", fig(v[0]), n, if n == 1 { "coin" } else { "coins" }, fig(v[1]));
    let g = Graph { at: [12.0, 9.0, 85.0, 48.0], x: [-0.5, n as f64 + 0.5], y: [0.0, top] };
    let mut c = canvas(76.0, &head).line([[12.0, 57.0], [12.0, 9.0], [97.0, 9.0]], "dim", 1.0).text([11.0, 55.5], fig(top), "dim", -1).text([13.0, 58.5], "how many throws", "dim", 1).text([97.0, 0.8], "heads in one throw", "dim", -1);
    for (k, (x, w)) in s.iter().zip(&want).enumerate() {
        let k = k as f64;
        if *x > 0.0 { c = c.area([g.place([k - 0.45, 0.0]), g.place([k + 0.45, 0.0]), g.place([k + 0.45, *x]), g.place([k - 0.45, *x])], "series1") }
        let y = w * v[0];
        c = c.line([g.place([k - 0.45, y]), g.place([k + 0.45, y])], "series2", 2.4);
        if n < 13 || k as usize % 5 == 0 { c = c.text([g.place([k, 0.0])[0], 5.0], fig(k), "dim", 0) }
    }
    legend(c, 65.0, &[("thrown", "series1"), ("expected", "series2")])
}
pub const COINS: World = World {
    name: "coins", also: "coins piling up|coin flips|coin tosses|flipping coins|tossing coins|throwing coins|coin flipping|coin tossing|coin flip|coin toss|a coin flip|a coin toss|galton board|a galton board|galton box|bean machine|bell curve|law of large numbers", title: "Coins that pile up",
    dials: &[dial("time", "throws so far", "", 200.0, 0.0, 1000.0, 1), dial("coins", "coins in one throw", "", 10.0, 1.0, 20.0, 1), dial("heads", "chance of heads", "", 0.5, 0.0, 1.0, 100), dial("run", "number of the run", "", 1.0, 1.0, 99.0, 1)],
    rule: Rule::Turns(coins), names: &[("throws", ""), ("heads in a throw, on average", ""), ("heads expected", "")], tell: coin_tell, draw: coin_draw,
    laws: &[("P[k] == Binomial[n, k] p^k (1 - p)^(n - k)", "The chance that k of n coins show heads. The marks over the piles are this chance times the number of throws."), ("m == n p", "So many heads there are on average."), ("s == Sqrt[n p (1 - p)]", "And so far from it a throw usually is.")],
    limits: "The coins do not know what fell before: after five heads the next is as open as ever. The numbers come from a generator that gives the same run again for the same number, so this is no way to draw lots.",
    kept: Some(("number of throws", |_, v, ts| v.iter().zip(ts).map(|(s, t)| (s.iter().sum::<f64>() - t.floor()).abs()).fold(0.0, f64::max))), cite: WIKI,
};

// ---------- a queue ----------
// Settings: people and served by one desk in an hour, desks, run. State: waiting, being served, came, waited so far, begun.
fn queue(p: &[f64], r: &mut Random, ts: &[f64]) -> Vec<Vec<f64>> {
    let end = ts.last().copied().unwrap_or(0.0);
    // The time to the next one, when nobody can say how long it has been since the last
    let gap = |r: &mut Random, rate: f64| -(-r.unit()).ln_1p() * 60.0 / rate;
    let mut free = vec![0.0f64; p[2] as usize];
    let (mut t, mut v) = (gap(r, p[0]), vec![]);
    while t <= end {
        let desk = (0..free.len()).fold(0, |a, b| if free[b] < free[a] { b } else { a });
        let begin = t.max(free[desk]);
        free[desk] = begin + gap(r, p[1]);
        v.push([t, begin, free[desk]]);
        t += gap(r, p[0]);
    }
    ts.iter().map(|t| {
        let came = v.iter().filter(|c| c[0] <= *t).count() as f64;
        let begun = v.iter().filter(|c| c[1] <= *t);
        let (n, w) = begun.clone().fold((0.0, 0.0), |a, c| (a.0 + 1.0, a.1 + c[1] - c[0]));
        vec![came - n, begun.filter(|c| c[2] > *t).count() as f64, came, w, n]
    }).collect()
}
/// How long people wait on average in the long run, in minutes, by the formula of Erlang; nothing if the queue grows for ever.
fn wait(p: &[f64]) -> Option<f64> {
    let (c, a) = (p[2] as usize, p[0] / p[1]);
    let busy = a / c as f64;
    if busy >= 1.0 { return None }
    let (mut term, mut sum) = (1.0, 0.0);
    for k in 1..=c { sum += term; term *= a / k as f64 }
    let last = term / (1.0 - busy);
    Some(last / (sum + last) / (c as f64 * p[1] - p[0]) * 60.0)
}
fn queue_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let people = |n: f64| if n == 1.0 { "1 person waits".into() } else { format!("{} people wait", fig(n)) };
    let mut c = canvas(76.0, &format!("After {} minutes: {}, {} at the desks", fig(t), people(s[0]), fig(s[1])));
    for k in 0..p[2] as usize {
        let y = 66.0 - 5.0 * k as f64;
        c = c.line([[90.0, y - 1.9], [97.0, y - 1.9], [97.0, y + 1.9], [90.0, y + 1.9], [90.0, y - 1.9]], "ink", 1.4);
        // The desks are alike, so the first ones are shown as busy
        if (k as f64) < s[1] { c = c.disc([87.0, y], 1.5, "series1") }
    }
    let shown = s[0].min(75.0) as usize;
    for k in 0..shown { c = c.disc([80.0 - 5.0 * (k / 5) as f64, 66.0 - 5.0 * (k % 5) as f64], 1.5, "series2") }
    let c = c.text([97.0, 38.5], match wait(p) { Some(w) => format!("So far {} minutes of waiting each; in the long run {}", fig(s[3] / s[4].max(1.0)), fig(w)), None => "More come than can be served: the queue grows and grows".into() }, "dim", -1);
    let g = Graph { at: [12.0, 8.0, 85.0, 24.0], x: [0.0, ts[ts.len() - 1]], y: [0.0, round_up(all.iter().map(|s| s[0]).fold(4.0, f64::max))] };
    let c = g.frame(c, "minutes", "people waiting");
    let steps = ts.iter().zip(all).scan(0.0, |old, (t, s)| { let v = [[*t, *old], [*t, s[0]]]; *old = s[0]; Some(v) }).flatten();
    g.now(g.curve(c, steps, "series2", 1.4), t, &[(s[0], "series2")])
}
pub const QUEUE: World = World {
    name: "queue", also: "a queue|queues|waiting line|a waiting line|waiting in line|checkout|a checkout|supermarket checkout|queue at a shop|a queue at a shop|queue in a shop|a queue in a shop|queue at the bank|a queue at the bank|queue at the checkout|a queue at the checkout|people in a queue|queueing|queuing|bank queue", title: "A queue at the desk",
    dials: &[dial("time", "time in minutes", "min", 120.0, 0.0, 480.0, 1), dial("arrivals", "people who come in an hour", "", 10.0, 1.0, 60.0, 1), dial("service", "people that one desk serves in an hour", "", 12.0, 1.0, 60.0, 1), dial("desks", "open desks", "", 1.0, 1.0, 5.0, 1), dial("run", "number of the run", "", 1.0, 1.0, 99.0, 1)],
    rule: Rule::Turns(queue), names: &[("waiting", ""), ("being served", ""), ("came so far", ""), ("waiting time so far, on average", "min")], tell: |_, _, s| vec![s[0], s[1], s[2], s[3] / s[4].max(1.0)], draw: queue_draw,
    laws: &[("u == l/(c m)", "How busy the desks are: l people come in an hour, and each of c desks serves m of them. At 1 the queue never ends."), ("W == u/(m - l)", "One desk: so many hours people wait on average in the long run. Close to full it shoots up."), ("Q == l W", "And so many people stand there on average (the law of Little).")],
    limits: "People come by pure chance and evenly over the day, nobody turns round at a long queue, and all desks share one line. How long somebody takes is chance as well. Real shops have busy hours.",
    kept: Some(("number of people", |_, v, _| v.iter().map(|s| (s[2] - s[0] - s[4]).abs()).fold(0.0, f64::max))), cite: WIKI,
};

// ---------- an epidemic ----------
// Settings: infected by one, days ill, ill and immune at the start. State: shares of healthy, ill, over.
fn epidemic_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let mut c = canvas(104.0, &format!("Day {}: {} ill, {} not yet, {} over it", fig(t), percent(s[1]), percent(s[0]), percent(s[2])));
    // A hundred people in a square of 5 by 20: shares, rounded so that they add up
    let ill = (s[1] * 100.0).ceil().min(100.0) as usize;
    let over = ((s[2] * 100.0).round() as usize).min(100 - ill);
    for k in 0..100 {
        c = c.disc([4.5 + 4.8 * (k % 20) as f64, 92.0 - 4.8 * (k / 20) as f64], 1.8, if k < over { "tint2" } else if k < over + ill { "series2" } else { "tint1" });
    }
    let c = legend(c, 64.0, &[("not yet", "tint1"), ("ill", "series2"), ("over it or immune", "tint2")]);
    let g = Graph { at: [12.0, 18.0, 85.0, 38.0], x: [0.0, ts[ts.len() - 1]], y: [0.0, 100.0] };
    let c = g.frame(c, "days", "of a hundred people");
    let curve = |c: Picture, k: usize, colour: &str| g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, 100.0 * s[k]]), colour, 2.0);
    let c = curve(curve(curve(c, 0, "series1"), 2, "series3"), 1, "series2");
    let c = g.now(c, t, &[(100.0 * s[0], "series1"), (100.0 * s[2], "series3"), (100.0 * s[1], "series2")]);
    let need = if p[0] > 1.0 { format!("It shrinks as soon as {} are immune", percent(1.0 - 1.0 / p[0])) } else { "One infects at most one other: it dies out".into() };
    c.text([50.0, 7.5], need, "dim", 0).text([50.0, 2.5], "A model to learn from, and no forecast", "dim", 0)
}
fn epidemic_kept(p: &[f64], s: &[f64]) -> f64 {
    s[0] + s[1] - if p[0] > 0.0 { s[0].ln() / p[0] } else { 0.0 }
}
pub const EPIDEMIC: World = World {
    name: "epidemic", also: "an epidemic|epidemics|a pandemic|pandemic|sir|sir model|the sir model|spread of a disease|spread of disease|disease spread|a disease spreading|the spread of a disease|spread of a virus|virus|a virus|infection|an infection|flu|the flu|flu epidemic|outbreak|an outbreak|disease|a disease|contagious disease|a contagious disease", title: "An epidemic: a model to learn from",
    dials: &[dial("time", "time in days", "d", 0.0, 0.0, 200.0, 1), dial("reproduction", "how many one ill person infects at first", "", 2.0, 0.1, 8.0, 10), dial("ill", "days that somebody infects others", "d", 7.0, 1.0, 30.0, 1), dial("infected", "share that is ill at the start", "", 0.001, 0.0001, 0.1, 10000), dial("immune", "share that is immune at the start", "", 0.0, 0.0, 0.89, 100)],
    rule: Rule::Rates(|p| vec![1.0 - p[2] - p[3], p[2], p[3]], |p, s, d| { let (new, well) = (p[0] / p[1] * s[0] * s[1], s[1] / p[1]); d[0] = -new; d[1] = new - well; d[2] = well }, |p, _| 0.05 * p[1] / (p[0] + 1.0)),
    names: &[("not yet ill", ""), ("ill", ""), ("over it or immune", "")], tell: |_, _, s| s.to_vec(), draw: epidemic_draw,
    laws: &[("s'[t] == -R/D s[t] i[t]", "Whoever is ill infects R others in D days, but only those who are still healthy: the share s."), ("i'[t] == R/D s[t] i[t] - i[t]/D", "The ill become more by those who are infected and fewer by those who get over it."), ("r'[t] == i[t]/D", "Whoever is over it stays immune."), ("h == 1 - 1/R", "If this share is immune, one ill person infects less than one other, and the epidemic shrinks.")],
    limits: "This is a teaching model and no forecast. Everybody meets everybody equally often, nobody changes what they do, nobody is born or dies, and whoever was ill stays immune. The settings describe no real illness. For real ones ask a health office (Kermack and McKendrick 1927).",
    kept: Some(("a figure of the shares, s + i - ln(s)/R", |p, v, _| v.iter().map(|s| (epidemic_kept(p, s) - epidemic_kept(p, &v[0])).abs()).fold(0.0, f64::max))), cite: WIKI,
};

// ---------- traffic ----------
const ROAD: usize = 60;
// Settings: cars, top speed, dawdling, run. State: the way of each car since the start, with its first place, and its speed.
fn traffic(p: &[f64], r: &mut Random, ts: &[f64]) -> Vec<Vec<f64>> {
    let (n, top) = (p[0] as usize, p[1] as usize);
    let mut cells: Vec<usize> = (0..ROAD).collect();
    for k in 0..n { let j = k + r.below((ROAD - k) as u64) as usize; cells.swap(k, j) }
    cells.truncate(n);
    cells.sort_unstable();
    let (mut at, mut v, mut done) = (cells, vec![0usize; n], 0u32);
    ts.iter().map(|t| {
        while done < *t as u32 {
            // All cars look first and drive then
            for k in 0..n {
                let ahead = if k + 1 < n { at[k + 1] } else { at[0] + ROAD };
                v[k] = (v[k] + 1).min(top).min(ahead - at[k] - 1);
                if v[k] > 0 && r.unit() < p[2] { v[k] -= 1 }
            }
            for k in 0..n { at[k] += v[k] }
            done += 1;
        }
        at.iter().chain(&v).map(|x| *x as f64).collect()
    }).collect()
}
fn traffic_tell(p: &[f64], _: f64, s: &[f64]) -> Vec<f64> {
    let v = &s[p[0] as usize..];
    let mean = v.iter().sum::<f64>() / p[0];
    vec![mean, v.iter().filter(|v| **v == 0.0).count() as f64, mean * p[0] / ROAD as f64]
}
fn traffic_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let (n, v) = (p[0] as usize, traffic_tell(p, t, s));
    let end = ts[ts.len() - 1];
    let (x, y) = (|c: f64| 4.0 + 1.55 * (c + 0.5), |t: f64| 78.0 - 70.0 * t / end);
    let round = |c: f64| c % ROAD as f64;
    let mut c = canvas(98.0, &format!("After {} steps: {} of {} cars stand, mean speed {}", fig(t), fig(v[1]), n, fig(v[0])))
        .line([[4.0, 84.0], [97.0, 84.0]], "dim", 1.0).line([[4.0, 89.5], [97.0, 89.5]], "dim", 1.0);
    for k in 0..n {
        let (a, b) = (x(round(s[k])), if s[n + k] == 0.0 { "bad" } else { "series1" });
        c = c.area([[a - 0.65, 85.4], [a + 0.65, 85.4], [a + 0.65, 88.1], [a - 0.65, 88.1]], b);
    }
    // The way of every car, downwards in time. At the end of the road it begins again on the left
    let (mut run, mut stand): (Vec<Vec<[f64; 2]>>, Vec<[[f64; 2]; 2]>) = (vec![], vec![]);
    let turns: Vec<(f64, &Vec<f64>)> = ts.iter().copied().zip(all).filter(|q| q.0.fract() == 0.0 && q.0 <= t).collect();
    for k in 0..n {
        let mut line: Vec<[f64; 2]> = vec![];
        for w in turns.windows(2) {
            let ((t0, a), (t1, b)) = (w[0], w[1]);
            let (p0, p1) = ([x(round(a[k])), y(t0)], [x(round(b[k])), y(t1)]);
            if line.is_empty() { line.push(p0) }
            // What goes on in the same way is one stroke: a road full of cars has thousands of steps
            if b[n + k] == 0.0 { match stand.last_mut() { Some(l) if l[1] == p0 => l[1] = p1, _ => stand.push([p0, p1]) } }
            if p1[0] < p0[0] { run.push(std::mem::take(&mut line)); continue }
            if let [.., q, _] = line[..] { if ((p0[0] - q[0]) * (p1[1] - p0[1]) - (p1[0] - p0[0]) * (p0[1] - q[1])).abs() < 1e-9 { line.pop(); } }
            line.push(p1);
        }
        if line.len() > 1 { run.push(line) }
    }
    for l in run.into_iter().filter(|l| l.len() > 1) { c = c.line(l, "series1", 0.7) }
    for l in stand { c = c.line(l, "bad", 1.8) }
    legend(c, 3.5, &[("driving", "series1"), ("standing", "bad")]).text([4.0, 3.5], "time runs downwards", "dim", 1)
}
pub const TRAFFIC: World = World {
    name: "traffic", also: "a traffic jam|traffic jam|traffic jams|cars on a road|cars|a road|road traffic|traffic flow|phantom jam|phantom traffic jam|a phantom traffic jam|motorway|highway traffic", title: "Traffic on a ring road",
    dials: &[dial("time", "steps", "", 60.0, 0.0, 100.0, 1), dial("cars", "cars on 60 places", "", 18.0, 1.0, 55.0, 1), dial("top", "top speed in places a step", "", 5.0, 1.0, 9.0, 1), dial("dawdling", "chance that a driver dawdles", "", 0.3, 0.0, 1.0, 100), dial("run", "number of the run", "", 1.0, 1.0, 99.0, 1)],
    rule: Rule::Turns(traffic), names: &[("mean speed", ""), ("standing cars", ""), ("cars that pass a place in a step", "")], tell: traffic_tell, draw: traffic_draw,
    laws: &[("v == Min[v + 1, vmax, gap]", "Everybody speeds up by one, but not above the limit and not into the car in front."), ("v == Max[v - 1, 0]", "And with some chance somebody drives one slower than possible. Without that there are no jams out of nothing."), ("q == Min[d vmax, 1 - d]", "Without dawdling, after some time: so many cars pass each place in a step, for d cars on each place.")],
    limits: "There is one lane in a ring, nobody overtakes, and all cars and drivers are alike. Places and steps are only roughly a car length and a second. It shows how a jam can come from nothing and says nothing about your way to work (model of Nagel and Schreckenberg).",
    kept: Some(("order of the cars", |p, v, _| { let n = p[0] as usize; v.iter().filter(|s| (0..n).any(|k| (if k + 1 < n { s[k + 1] } else { s[0] + ROAD as f64 }) <= s[k])).count() as f64 })), cite: WIKI,
};
