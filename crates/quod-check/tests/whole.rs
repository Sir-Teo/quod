//! Lists of solutions: that a complete one is accepted, and that one with something missing never is.
use quod_check::all_solutions;
use quod_expr::{parse, Expr};

fn p(s: &str) -> Expr {
    parse(s).unwrap_or_else(|e| panic!("{s}: {}", e.msg))
}
fn list(e: &Expr) -> Vec<Expr> {
    e.args_of("List").map_or(vec![e.clone()], |v| v.to_vec())
}
type Solution = Vec<(Expr, Expr)>;
/// `equations | variables | domain | solutions | conditions`
struct Case {
    eqs: Vec<Expr>,
    limits: Vec<Expr>,
    vars: Vec<Expr>,
    dom: String,
    sols: Vec<Solution>,
    given: Vec<Expr>,
}
fn read(line: &str) -> Case {
    let f: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
    let (rel, eqs): (Vec<Expr>, Vec<Expr>) = list(&p(f[0])).into_iter().partition(|q| q.args().len() == 2 && matches!(q.head_name(), Some("Unequal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")));
    let eqs = eqs.iter().map(|q| q.args_of("Equal").map_or(q.clone(), |a| Expr::call("Subtract", a.to_vec()))).collect();
    let sols = list(&p(f[3])).iter().map(|s| list(s).iter().map(|r| (r.args()[0].clone(), r.args()[1].clone())).collect()).collect();
    Case { eqs, limits: rel, vars: list(&p(f[1])), dom: f[2].into(), sols, given: f.get(4).map_or(vec![], |g| list(&p(g))) }
}
fn accepts(c: &Case, sols: &[Solution]) -> bool {
    all_solutions(&c.eqs, &c.limits, &c.vars, sols, &c.dom, &c.given).is_some()
}
const COMPLETE: &[&str] = &[
    "x^2==4 | x | Complexes | {{x->2},{x->-2}}",
    "x^2==-4 | x | Complexes | {{x->2I},{x->-2I}}",
    "x^2==-4 | x | Reals | {}",
    "x^3==1 | x | Reals | {{x->1}}",
    "x^4==1 | x | Complexes | {{x->1},{x->-1},{x->I},{x->-I}}",
    "x^4+x^2+1==0 | x | Reals | {}",
    "x^3/x==0 | x | Complexes | {}",
    "(x^2-x)/x==0 | x | Complexes | {{x->1}}",
    "1/x==0 | x | Complexes | {}",
    "x^3-2x+1==0 | x | Complexes | {{x->1},{x->(-1+Sqrt[5])/2},{x->(-1-Sqrt[5])/2}}",
    "{x^2==4, x>0} | x | Reals | {{x->2}}",
    "{x^2==4, x!=2} | x | Complexes | {{x->-2}}",
    "2x==1 | x | Integers | {}",
    "x^2==2 | x | Integers | {}",
    "a x==b | x | Complexes | {{x->b/a}} | {a!=0}",
    "a x^2+b x+c==0 | x | Complexes | {{x->(-b+Sqrt[b^2-4a c])/(2a)},{x->(-b-Sqrt[b^2-4a c])/(2a)}} | {a!=0}",
    // Systems
    "{x+y==3,x-y==1} | {x,y} | Complexes | {{x->2,y->1}}",
    "{x+y==3,2x+2y==6} | {x,y} | Complexes | {{x->3-y}}",
    "{x+y==3,2x+2y==6} | {x,y} | Complexes | {{y->3-x}}",
    "{x+y==3,x+y==4} | {x,y} | Complexes | {}",
    "{x+y+z==6,x-y==0,2x+z==7} | {x,y,z} | Reals | {}",
    "{x+y+z==6,x-y==0,x+z==4} | {x,y,z} | Reals | {{x->2,y->2,z->2}}",
    "{x+2y+3z==1,4x+5y+6z==2,7x+8y+10z==3} | {x,y,z} | Complexes | {{x->-1/3,y->2/3,z->0}}",
    "{x^2+y^2==5,x y==2} | {x,y} | Complexes | {{x->1,y->2},{x->2,y->1},{x->-1,y->-2},{x->-2,y->-1}}",
    "{x^2+y^2==1,y==x^2} | {x,y} | Reals | {{x->Sqrt[(Sqrt[5]-1)/2],y->(Sqrt[5]-1)/2},{x->-Sqrt[(Sqrt[5]-1)/2],y->(Sqrt[5]-1)/2}}",
    "{x y==0} | {x,y} | Complexes | {{x->0},{y->0}}",
    "{x y==0,x/y==0} | {x,y} | Complexes | {{x->0}}",
    "{a x+b y==1,x-y==0} | {x,y} | Complexes | {{x->1/(a+b),y->1/(a+b)}} | {a+b!=0}",
    // Without a condition: where a + b is 0 there are no solutions, so none is missing.
    "{a x+b y==1,x-y==0} | {x,y} | Complexes | {{x->1/(a+b),y->1/(a+b)}}",
    "{x+y+z==6,x^2+y^2+z^2==14,x==1} | {x,y,z} | Complexes | {{x->1,y->2,z->3},{x->1,y->3,z->2}}",
    "{x+y==3,E^x==1} | {x,y} | Reals | {{x->0,y->3}}",
    "{Sqrt[2]x+y==0,2x+Sqrt[2]y==0} | {x,y} | Complexes | {{y->-Sqrt[2]x}}",
    // Equal numbers that are written differently
    "{x+Sqrt[3+2Sqrt[2]]y==0,x+(1+Sqrt[2])y==0} | {x,y} | Complexes | {{x->-(1+Sqrt[2])y}}",
    "(Sqrt[3+2Sqrt[2]]-1-Sqrt[2])x^2+x==1 | x | Complexes | {{x->1}}",
    "Cos[ArcSin[3/5]+ArcCos[3/5]]x^2+x==1 | x | Complexes | {{x->1}}",
    "{x+Cos[Pi/5]y==0,x+(1+Sqrt[5])/4 y==0} | {x,y} | Complexes | {{x->-Cos[Pi/5]y}}",
    // One unknown inside other functions
    "Sqrt[x+3]==x-3 | x | Reals | {{x->6}}",
    "Sqrt[x]==-1 | x | Reals | {}",
    "Sqrt[x]+Sqrt[x+5]==5 | x | Reals | {{x->4}}",
    "Abs[x-1]==2 | x | Reals | {{x->3},{x->-1}}",
    "Abs[x]+Abs[x-1]==3 | x | Reals | {{x->2},{x->-1}}",
    "Abs[x]==-1 | x | Reals | {}",
    "E^x==2 | x | Reals | {{x->Log[2]}}",
    "E^x==-2 | x | Reals | {}",
    "E^(2x)-3E^x+2==0 | x | Reals | {{x->0},{x->Log[2]}}",
    "2^x==3^(x-1) | x | Reals | {{x->Log[3]/(Log[3]-Log[2])}}",
    "x E^x==0 | x | Reals | {{x->0}}",
    "Log[x]==2 | x | Reals | {{x->E^2}}",
    "Log[x]+Log[x-3]==Log[4] | x | Reals | {{x->4}}",
    "Log[2,x]==3 | x | Reals | {{x->8}}",
    "Sin[x]==0 | x | Reals | {{x->Pi C[1]}}",
    "Sin[x]==1/2 | x | Reals | {{x->Pi/6+2Pi C[1]},{x->5Pi/6+2Pi C[1]}}",
    "Sin[x]==1/3 | x | Reals | {{x->ArcSin[1/3]+2Pi C[1]},{x->Pi-ArcSin[1/3]+2Pi C[1]}}",
    "Cos[x]==1/3 | x | Reals | {{x->ArcCos[1/3]+2Pi C[1]},{x->2Pi C[1]-ArcCos[1/3]}}",
    "Sin[x]==2 | x | Reals | {}",
    "Cos[2x]==1/2 | x | Reals | {{x->Pi/6+Pi C[1]},{x->-Pi/6+Pi C[1]}}",
    "Tan[x]==1 | x | Reals | {{x->Pi/4+Pi C[1]}}",
    "Tan[x]==5 | x | Reals | {{x->ArcTan[5]+Pi C[1]}}",
    "Sin[x]==Cos[x] | x | Reals | {{x->Pi/4+Pi C[1]}}",
    "Sin[x]^2==1 | x | Reals | {{x->Pi/2+Pi C[1]}}",
    "2Sin[x]^2+3Cos[x]-3==0 | x | Reals | {{x->2Pi C[1]},{x->Pi/3+2Pi C[1]},{x->-Pi/3+2Pi C[1]}}",
    "Sin[2x]==Sin[x] | x | Reals | {{x->Pi C[1]},{x->Pi/3+2Pi C[1]},{x->-Pi/3+2Pi C[1]}}",
    "Sin[x]Cot[x]==0 | x | Reals | {{x->Pi/2+Pi C[1]}}",
    "Sin[x]/Tan[x]==0 | x | Reals | {}",
    "Tan[x]Cos[x]==1 | x | Reals | {}",
    "x/Log[x]==0 | x | Reals | {}",
    "Sin[x]Tan[x]==0 | x | Reals | {{x->Pi C[1]}}",
    "ArcSin[x]==Pi/6 | x | Reals | {{x->1/2}}",
    "Cos[x]==0 | x | Reals | {{x->Pi/2+2Pi C[1]},{x->-Pi/2+2Pi C[1]}}",
];
#[test]
fn complete_lists_are_accepted_and_shorter_ones_are_not() {
    let mut bad = vec![];
    for line in COMPLETE {
        let c = read(line);
        if !accepts(&c, &c.sols) {
            bad.push(format!("refused: {line}"));
        }
        for k in 0..c.sols.len() {
            let mut less = c.sols.clone();
            less.remove(k);
            if accepts(&c, &less) {
                bad.push(format!("accepted without solution {k}: {line}"));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
/// Something is missing, or what the list needs is not said.
#[test]
fn incomplete_lists_are_refused() {
    for line in [
        "x^2+1==0 | x | Complexes | {}",
        "x^3==1 | x | Complexes | {{x->1}}",
        "a x==b | x | Complexes | {{x->b/a}}",
        "a x==0 | x | Complexes | {{x->0}}",
        "x^a==0 | x | Reals | {}",
        "Sqrt[x^2]==x | x | Reals | {{x->0}}",
        "E^x==-1 | x | Complexes | {}",
        "Abs[x]==1 | x | Complexes | {{x->1},{x->-1}}",
        "Sin[x]==0 | x | Reals | {{x->2Pi C[1]}}",
        "Sin[x]==0 | x | Reals | {{x->Pi C[1]}} | {C[1]>=0}",
        "Sin[x]==1/2 | x | Reals | {{x->Pi/6+2Pi C[1]}}",
        "Cos[x]==x | x | Reals | {}",
        "Cos[x]==x | x | Reals | {{x->1}}",
        "x^5-x-1==0 | x | Reals | {}",
        "{x^2+y^2==1} | {x,y} | Complexes | {{x->0,y->1}}",
        "{x^2+y^2==-1} | {x,y} | Complexes | {}",
        "{x y==0} | {x,y} | Complexes | {{x->0}}",
        "x^2==4 | x | Integers | {{x->2}}",
        "{a^2==b^2+c^2-2b c 4/5,b^2==a^2+c^2-2a c 3/5,c^2==a^2+b^2-2a b Cos[Pi-ArcCos[3/5]-ArcCos[4/5]]} | {a,b,c} | Complexes | {{a->0,b->0,c->0}}",
    ] {
        let c = read(line);
        assert!(!accepts(&c, &c.sols), "{line}");
    }
}
/// `C[1]` is a whole number, and nothing else is known of it.
#[test]
fn members_of_a_family() {
    for s in ["Sin[Pi C[1]]", "Sin[Pi C[1]]Tan[Pi C[1]]", "Cos[Pi C[1]]^2-1", "Sin[3(Pi/6+2Pi C[1]/3)]-1", "Tan[Pi/4+Pi C[1]]-1"] {
        assert!(quod_check::zero(&p(s)).is_some(), "{s}");
    }
    for s in ["Cos[Pi C[1]]-1", "Sin[Pi C[1]/2]", "Sin[C[1]]", "C[1]", "C[1]^2-C[1]", "Sin[Pi C[2]]"] {
        assert!(quod_check::zero(&p(s)).is_none(), "{s}");
    }
    for s in ["Cos[Pi C[1]]", "Sin[Pi/2+Pi C[1]]", "Cos[Pi C[1]]-2"] {
        assert!(quod_check::never_zero(&p(s)).is_some(), "{s}");
    }
    for s in ["Sin[Pi C[1]]", "Cos[Pi C[1]]-1", "Cos[Pi C[1]/2]", "C[1]-3", "Sin[Pi/2+Pi C[1]]+1"] {
        assert!(quod_check::never_zero(&p(s)).is_none(), "{s}");
    }
}
