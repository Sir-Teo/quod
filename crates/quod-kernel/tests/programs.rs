//! Random programs with assignments, scopes, loops, jumps and definitions. Running one with a symbol and putting a
//! number in afterwards must agree with running it with the number, wherever the conditions of the answer hold.
use quod_expr::{parse, Expr};
use quod_kernel::{session, Kernel, Record};
use quod_num::work::Limits;

struct Gen {
    r: u64,
    params: Vec<&'static str>,
}
impl Gen {
    fn below(&mut self, n: usize) -> usize {
        self.r ^= self.r << 13;
        self.r ^= self.r >> 7;
        self.r ^= self.r << 17;
        ((self.r >> 11) % n as u64) as usize
    }
    fn pick(&mut self, v: &[&'static str]) -> &'static str {
        v[self.below(v.len())]
    }
    fn atom(&mut self) -> String {
        match self.below(6) {
            0 | 1 => "X".into(),
            2 if !self.params.is_empty() && self.below(3) > 0 => self.pick(&self.params.clone()).into(),
            2 => self.pick(&["a", "b", "c"]).into(),
            3 => "(X/X)".into(),
            _ => self.below(4).to_string(),
        }
    }
    fn test(&mut self, d: usize) -> String {
        let op = self.pick(&["<", ">", "==", "<=", "!="]);
        format!("({}{op}{})", self.expr(d), self.expr(d))
    }
    fn body(&mut self, d: usize) -> String {
        let v: Vec<String> = (0..1 + self.below(3)).map(|_| self.expr(d)).collect();
        format!("({})", v.join(";"))
    }
    /// With another name in scope.
    fn within(&mut self, name: &'static str, f: fn(&mut Gen, usize) -> String, d: usize) -> String {
        self.params.push(name);
        let s = f(self, d);
        self.params.pop();
        s
    }
    fn expr(&mut self, d: usize) -> String {
        if d == 0 {
            return self.atom();
        }
        let d = d - 1;
        match self.below(25) {
            0 => self.atom(),
            1 | 2 => format!("({}+{})", self.expr(d), self.expr(d)),
            3 => format!("({}*{})", self.expr(d), self.expr(d)),
            4 => format!("({}/{})", self.expr(d), self.expr(d)),
            5 => format!("({}-{})", self.expr(d), self.expr(d)),
            6 => format!("If[{},{},{}]", self.test(d), self.expr(d), self.expr(d)),
            7 => format!("{{{},{}}}", self.expr(d), self.expr(d)),
            8 => format!("{}[{}]", self.pick(&["f", "g"]), self.expr(d)),
            9 => format!("h[{},{}]", self.expr(d), self.expr(d)),
            10 | 11 => {
                let (h, v, i) = (self.pick(&["Module", "With"]), self.pick(&["x", "y", "a"]), self.expr(d));
                format!("{h}[{{{v}={i}}},{}]", self.within(v, Gen::body, d))
            }
            12 => {
                let v = self.pick(&["a", "b", "c"]);
                format!("Block[{{{v}={}}},{}]", self.expr(d), self.body(d))
            }
            13 => {
                let v = self.pick(&["x", "y", "a"]);
                format!("Function[{{{v}}},{}][{}]", self.within(v, Gen::expr, d), self.expr(d))
            }
            14 | 15 => {
                let (h, v, n) = (self.pick(&["Table", "Sum", "Do"]), self.pick(&["i", "j"]), 1 + self.below(3));
                format!("{h}[{},{{{v},{n}}}]", self.within(v, Gen::body, d))
            }
            16 | 17 => format!("({}={})", self.pick(&["a", "b", "c"]), self.expr(d)),
            18 => format!("({}:={})", self.pick(&["a", "b", "c"]), self.expr(d)),
            19 => format!("Catch[{}]", self.body(d)),
            20 => format!("Throw[{}]", self.expr(d)),
            21 => format!("Map[{},{{{},{}}}]", self.pick(&["f", "g"]), self.expr(d), self.expr(d)),
            22 => format!("{{{},{}}}[[{}]]", self.expr(d), self.expr(d), 1 + self.below(2)),
            23 => format!("({}{}{})", self.test(d), self.pick(&["&&", "||"]), self.test(d)),
            _ => self.definition(d),
        }
    }
    fn definition(&mut self, d: usize) -> String {
        let f = self.pick(&["f", "g"]);
        format!("({f}[x_]:={})", self.within("x", Gen::body, d))
    }
    fn program(&mut self) -> Vec<String> {
        let mut v = vec![];
        for _ in 0..1 + self.below(4) {
            let d = 1 + self.below(3);
            v.push(if self.below(3) == 0 { self.definition(d) } else { self.expr(d) });
        }
        v.push("{a,b,c,f[1],g[2],h[1,2]}".into());
        v
    }
}
fn answers(program: &[String], x: &str) -> Vec<Record> {
    let mut k = session();
    let small = || Limits { units: Some(60_000), bytes: Some(1 << 26), ..Default::default() };
    program.iter().map(|s| k.answer(&parse(&s.replace('X', x)).unwrap(), small())).collect()
}
/// Variables of `Module` have other numbers in another run.
fn plain(e: &Expr) -> String {
    let s = e.to_string();
    let mut parts = s.split('$');
    let first = parts.next().unwrap().to_string();
    parts.fold(first, |s, p| s + p.trim_start_matches(|c: char| c.is_ascii_digit()))
}
#[test]
fn before_and_after() {
    let (mut compared, mut conditional) = (0, 0);
    for seed in 1..=4000u64 {
        let mut g = Gen { r: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, params: vec![] };
        for _ in 0..5 {
            g.below(2);
        }
        let p = g.program();
        let symbolic = answers(&p, "u");
        for x in ["0", "1", "2", "(-1)", "3"] {
            for (k, (s, n)) in symbolic.iter().zip(answers(&p, x)).enumerate() {
                let (Ok(v), Ok(want)) = (s.value(), n.value()) else { break };
                // A question that is still open may be answered differently once the number is known.
                let open = |e: &Expr| ["If", "Equal", "Less", "Greater", "LessEqual", "Unequal", "And", "Or"].iter().any(|h| e.any(&mut |t| t.head().is_sym(h)));
                if v.leaves().max(want.leaves()) > 5000 || open(v) {
                    break;
                }
                let mut q = session();
                let at = |q: &mut Kernel, e: &Expr| q.eval(&e.subst_raw(&Expr::sym("u"), &parse(x).unwrap())).map(|v| v.expr().clone());
                if !s.conditions().iter().all(|c| at(&mut q, &c.pred).is_ok_and(|v| v.is_sym("True") || v.head().is_sym("Element"))) {
                    conditional += 1;
                    continue;
                }
                let Ok(got) = at(&mut q, v) else { continue };
                let (got, want) = (plain(&got), plain(want));
                compared += 1;
                // Saying that there is no value where there is one is not wrong, only useless.
                assert!(got == want || got.contains("Infinity") || got.contains("Indeterminate"), "seed {seed}, u = {x}: {}\n  answer {}\n  then   {got}\n  but    {want}", p[..=k].join(" ;; "), s.show());
            }
        }
    }
    println!("{compared} answers compared, {conditional} left out by their conditions");
    assert!(compared > 10_000 && conditional > 1000, "{compared} {conditional}");
}
