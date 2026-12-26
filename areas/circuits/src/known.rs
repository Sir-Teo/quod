//! Circuits that have a name, with letters for their parts and a sentence about what they are for.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

struct Known {
    names: &'static [&'static str],
    parts: &'static str,
    says: &'static str,
}
const ALL: &[Known] = &[
    Known { names: &["rc low pass", "low pass rc", "rc lowpass", "rc integrator", "first order low pass", "low pass", "rc filter", "rc circuit"], parts: "V1 in 0 Vin; R1 in out R; C1 out 0 C", says: "Slow changes come through, fast ones are held back by the capacitor, which needs time to fill. At the frequency 1/(2 Pi R C) 71 % of the voltage is left" },
    Known { names: &["rc high pass", "high pass rc", "rc highpass", "rc differentiator", "first order high pass", "high pass"], parts: "V1 in 0 Vin; C1 in out C; R1 out 0 R", says: "Fast changes come through, slow ones and a constant voltage do not. At the frequency 1/(2 Pi R C) 71 % of the voltage is left" },
    Known { names: &["rl low pass", "low pass rl", "rl lowpass"], parts: "V1 in 0 Vin; L1 in out L; R1 out 0 R", says: "The coil resists fast changes of the current, so slow ones come through. At the frequency R/(2 Pi L) 71 % of the voltage is left" },
    Known { names: &["rl high pass", "high pass rl", "rl highpass"], parts: "V1 in 0 Vin; R1 in out R; L1 out 0 L", says: "For a constant voltage the coil is a wire and nothing is left; fast changes come through. At the frequency R/(2 Pi L) 71 % of the voltage is left" },
    Known { names: &["rlc low pass", "series rlc", "rlc series", "rlc circuit", "series rlc circuit", "lc low pass", "second order low pass"], parts: "V1 in 0 Vin; R1 in a R; L1 a out L; C1 out 0 C", says: "Coil and capacitor pass their energy to and fro. With a small R the voltage swings at the frequency 1/(2 Pi Sqrt[L C]) after every change" },
    Known { names: &["rlc band pass", "rlc bandpass", "band pass", "bandpass filter"], parts: "V1 in 0 Vin; L1 in a L; C1 a out C; R1 out 0 R", says: "Only frequencies near 1/(2 Pi Sqrt[L C]) come through, where coil and capacitor cancel each other" },
    Known { names: &["rlc notch", "notch filter", "band stop", "rlc band stop", "bandstop filter"], parts: "V1 in 0 Vin; R1 in out R; L1 out a L; C1 a 0 C", says: "Frequencies near 1/(2 Pi Sqrt[L C]) are taken out, because coil and capacitor together are a wire for them" },
    Known { names: &["voltage divider", "potential divider", "resistor divider"], parts: "V1 in 0 Vin; R1 in out R1; R2 out 0 R2", says: "Two resistors share a voltage as their values are: the larger one has the larger part. Whatever draws current at the output lowers it" },
    Known { names: &["wheatstone bridge", "bridge circuit", "resistor bridge"], parts: "V1 in 0 Vin; R1 in a R1; R2 a 0 R2; R3 in b R3; R4 b 0 R4", says: "Two dividers side by side. Between a and b there is no voltage if R1/R2 = R3/R4, so a small change of one resistor shows clearly" },
    Known { names: &["inverting amplifier", "inverting op amp", "inverting opamp"], parts: "V1 in 0 Vin; R1 in x R1; R2 x out R2; U1 0 x out", says: "The amplifier keeps x at 0 V. What flows in through R1 has to flow on through R2, so the output is -R2/R1 times the input" },
    Known { names: &["non-inverting amplifier", "noninverting amplifier", "non inverting amplifier", "non-inverting op amp"], parts: "V1 in 0 Vin; U1 in x out; R2 out x R2; R1 x 0 R1", says: "The amplifier keeps x at the voltage of the input, which is one part of the output. So the output is 1 + R2/R1 times the input" },
    Known { names: &["voltage follower", "buffer amplifier", "unity gain buffer", "op amp buffer", "opamp follower"], parts: "V1 in 0 Vin; U1 in out out; R1 out 0 R", says: "The output is as high as the input, but the current for the load comes from the amplifier and not from the input" },
    Known { names: &["summing amplifier", "adder amplifier", "op amp adder", "inverting summer"], parts: "V1 a 0 V1; V2 b 0 V2; R1 a x R1; R2 b x R2; R3 x out R3; U1 0 x out", says: "Both inputs push their current into x, which the amplifier keeps at 0 V. So the output is the sum of both, each with a weight, and turned round" },
    Known { names: &["difference amplifier", "differential amplifier", "subtractor", "op amp subtractor"], parts: "V1 a 0 V1; V2 b 0 V2; R1 a x R1; R2 x out R2; R3 b y R1; R4 y 0 R2; U1 y x out", says: "The output is R2/R1 times the second voltage minus the first. What both have in common falls out" },
    Known { names: &["op amp integrator", "opamp integrator", "integrator", "integrator circuit"], parts: "V1 in 0 Vin; R1 in x R; C1 x out C; U1 0 x out", says: "The current through R fills the capacitor, so the output adds up the input in the course of time, turned round. A constant input drives it to its limit" },
    Known { names: &["op amp differentiator", "opamp differentiator", "differentiator", "differentiator circuit"], parts: "V1 in 0 Vin; C1 in x C; R1 x out R; U1 0 x out", says: "The output is how fast the input changes, turned round. It makes noise louder, so in practice a small resistor stands before the capacitor" },
    Known { names: &["sallen-key low pass", "sallen key low pass", "sallen-key", "sallen key", "sallen key filter", "sallen-key filter"], parts: "V1 in 0 Vin; R1 in a R1; R2 a b R2; C1 a out C1; C2 b 0 C2; U1 b out out", says: "A low pass of the second order without a coil. Above its corner the output falls with the square of the frequency" },
];
fn find(t: &str) -> Option<usize> {
    let t = t.trim().to_lowercase().replace("op-amp", "op amp");
    let t = t.trim_end_matches(" circuit").trim_end_matches(" filter").trim_end_matches(" network");
    ALL.iter().position(|k| k.names.iter().any(|n| *n == t || n.trim_end_matches(" filter").trim_end_matches(" circuit") == t))
}
pub fn read(t: &str) -> Option<Expr> {
    find(t).map(|k| Expr::str(ALL[k].names[0]))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| find(t).is_some())
}
/// Every name of a circuit as [`find`] takes it, for the index: "rc" is enough for "rc circuit".
pub fn names(f: &mut dyn FnMut(&str)) {
    ALL.iter().flat_map(|k| k.names).for_each(|n| f(n.trim_end_matches(" filter").trim_end_matches(" circuit")));
}
fn chosen(cx: &Cx, e: &Expr) -> R<&'static Known> {
    match e.as_str().and_then(find) { Some(k) => Ok(&ALL[k]), None => cx.refuse(No::Input, say!("The circuits with a name are {names}", names = ALL.iter().map(|k| k.names[0]).collect::<Vec<_>>().join(", "))) }
}
pub fn circuit(cx: &mut Cx, a: &[Expr]) -> R {
    let k = chosen(cx, &a[0])?;
    cx.note(k.says);
    match crate::read::circuit(k.parts) { Some(c) => Ok(Out::Done(c)), None => Ok(Out::Same) }
}
#[cfg(test)]
mod tests {
    #[test]
    fn every_known_circuit_can_be_read() {
        for k in super::ALL {
            assert!(crate::read::circuit(k.parts).is_some(), "{}", k.names[0]);
            assert_eq!(super::find(k.names[0]), super::ALL.iter().position(|x| x.names[0] == k.names[0]));
        }
    }
}
