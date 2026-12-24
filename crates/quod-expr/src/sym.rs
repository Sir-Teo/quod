//! Symbols: a 32-bit id plus a serial number.
//!
//! * Names the kernel itself speaks about have compile-time ids (`sym::PLUS`), so dispatch is integer comparison.
//! * Names typed by people are appended once to a lock-free-to-read table.
//! * Temporaries made by `Module` are `(base id, serial)`. They never enter the table, so they cannot leak.
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sym {
    id: u32,
    serial: u32,
}
struct Entry {
    name: &'static str,
    /// Lower-case copy, for ordering without allocation.
    key: Box<str>,
    /// Depends only on the name, so it is the same in every session and on every machine.
    hash: u64,
}
const FIRST: u32 = 1024; // capacity of chunk 0; chunk k holds FIRST << k
static CHUNKS: [OnceLock<Box<[OnceLock<Entry>]>>; 22] = [const { OnceLock::new() }; 22];
/// A start enters thousands of names. They are short, and nobody gains anything by choosing ones that collide.
#[derive(Clone, Default)]
struct Short(u64);
impl std::hash::Hasher for Short {
    fn write(&mut self, b: &[u8]) {
        self.0 = b.iter().fold(self.0, |h, b| (h ^ *b as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23));
    }
    fn finish(&self) -> u64 {
        self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}
type Names = HashMap<&'static str, u32, std::hash::BuildHasherDefault<Short>>;
static INDEX: OnceLock<RwLock<(Names, u32)>> = OnceLock::new();

fn slot(id: u32) -> &'static OnceLock<Entry> {
    let k = ((id / FIRST) + 1).ilog2();
    let start = ((1u32 << k) - 1) * FIRST;
    let c = CHUNKS[k as usize].get_or_init(|| (0..(FIRST << k)).map(|_| OnceLock::new()).collect());
    &c[(id - start) as usize]
}
fn put(id: u32, name: &'static str) {
    let e = Entry { name, key: if name.is_ascii() { name.to_ascii_lowercase() } else { name.to_lowercase() }.into(), hash: crate::hash_bytes(name.as_bytes()) };
    let _ = slot(id).set(e);
}
fn index() -> &'static RwLock<(Names, u32)> {
    INDEX.get_or_init(|| {
        let mut m = Names::default();
        for (i, n) in STATIC.iter().enumerate() {
            put(i as u32, n);
            m.insert(*n, i as u32);
        }
        RwLock::new((m, STATIC.len() as u32))
    })
}
impl Sym {
    const fn fixed(id: u32) -> Sym {
        Sym { id, serial: 0 }
    }
    pub fn new(s: &str) -> Sym {
        let ix = index();
        if let Some(&id) = ix.read().unwrap_or_else(|e| e.into_inner()).0.get(s) {
            return Sym { id, serial: 0 };
        }
        let mut w = ix.write().unwrap_or_else(|e| e.into_inner());
        if let Some(&id) = w.0.get(s) {
            return Sym { id, serial: 0 };
        }
        let id = w.1;
        let name: &'static str = Box::leak(s.to_string().into_boxed_str());
        put(id, name);
        w.0.insert(name, id);
        w.1 += 1;
        Sym { id, serial: 0 }
    }
    fn entry(self) -> &'static Entry {
        slot(self.id).get().unwrap_or_else(|| {
            index();
            slot(self.id).get().expect("symbol id without a table entry")
        })
    }
    /// The base name. A temporary prints as `name$serial`; use `Display` for that.
    pub fn name(&self) -> &'static str {
        self.entry().name
    }
    pub fn is(&self, s: &str) -> bool {
        self.serial == 0 && self.name() == s
    }
    pub fn id(self) -> usize {
        self.id as usize
    }
    /// The symbol with this number, if there is one.
    pub fn by_id(id: usize) -> Option<Sym> {
        let n = index().read().unwrap_or_else(|e| e.into_inner()).1;
        (id < n as usize).then_some(Sym { id: id as u32, serial: 0 })
    }
    pub fn serial(self) -> u32 {
        self.serial
    }
    /// A fresh variable based on this one. The caller owns the serial counter.
    pub fn temporary(self, serial: u32) -> Sym {
        Sym { id: self.id, serial }
    }
    /// A numbered slot of the evaluator's frame. Never seen outside the evaluator.
    pub fn local(i: u32) -> Sym {
        Sym { id: sym::LOCAL.id, serial: i + 1 }
    }
    pub fn as_local(self) -> Option<usize> {
        if self.id == sym::LOCAL.id && self.serial != 0 { Some(self.serial as usize - 1) } else { None }
    }
    pub(crate) fn stable_hash(self) -> u64 {
        let h = self.entry().hash;
        if self.serial == 0 { h } else { crate::mix(h, self.serial as u64) }
    }
    /// Known to the kernel at compile time.
    pub fn is_fixed(self) -> bool {
        self.serial == 0 && self.id < STATIC.len() as u32
    }
    pub(crate) fn order(self, o: Sym) -> std::cmp::Ordering {
        if self == o {
            return std::cmp::Ordering::Equal;
        }
        let (a, b) = (self.entry(), o.entry());
        a.key.cmp(&b.key).then_with(|| b.name.cmp(a.name)).then(self.serial.cmp(&o.serial))
    }
}
impl std::fmt::Display for Sym {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.serial == 0 { f.write_str(self.name()) } else { write!(f, "{}${}", self.name(), self.serial) }
    }
}
impl std::fmt::Debug for Sym {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self}")
    }
}
macro_rules! symbols {
    ($($id:ident $name:literal),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u32)]
        enum Ix { $($id),* }
        static STATIC: &[&str] = &[$($name),*];
        /// Symbols with compile-time ids.
        pub mod sym {
            use super::{Ix, Sym};
            $(pub const $id: Sym = Sym::fixed(Ix::$id as u32);)*
        }
    };
}
symbols! {
    LIST "List", PLUS "Plus", TIMES "Times", POWER "Power", TRUE "True", FALSE "False", NULL "Null", SEQUENCE "Sequence",
    RULE "Rule", RULE_DELAYED "RuleDelayed", SET "Set", SET_DELAYED "SetDelayed", UPSET "UpSet", TAGSET "TagSet",
    BLANK "Blank", BLANK_SEQ "BlankSequence", BLANK_NULL_SEQ "BlankNullSequence", PATTERN "Pattern", CONDITION "Condition",
    PATTERN_TEST "PatternTest", ALTERNATIVES "Alternatives", EXCEPT "Except", OPTIONAL "Optional", HOLD_PATTERN "HoldPattern",
    VERBATIM "Verbatim", REPEATED "Repeated", SLOT "Slot", SLOT_SEQ "SlotSequence", FUNCTION "Function", HOLD "Hold",
    HOLD_FORM "HoldForm", HOLD_COMPLETE "HoldComplete", RELEASE_HOLD "ReleaseHold", EVALUATE "Evaluate", UNEVALUATED "Unevaluated",
    INTEGER "Integer", RATIONAL "Rational", REAL "Real", COMPLEX "Complex", STRING "String", SYMBOL "Symbol",
    IF "If", WHICH "Which", SWITCH "Switch", WHILE "While", FOR "For", DO "Do", TABLE "Table", SUM "Sum", PARALLEL_TABLE "ParallelTable",
    MODULE "Module", BLOCK "Block", WITH "With", COMPOUND "CompoundExpression", RETURN "Return", BREAK "Break", CONTINUE "Continue",
    CATCH "Catch", THROW "Throw", AND "And", OR "Or", NOT "Not", EQUAL "Equal", UNEQUAL "Unequal", LESS "Less", GREATER "Greater",
    LESS_EQUAL "LessEqual", GREATER_EQUAL "GreaterEqual", SAMEQ "SameQ", UNSAMEQ "UnsameQ", MATCHQ "MatchQ", ELEMENT "Element",
    REALS "Reals", INTEGERS "Integers", COMPLEXES "Complexes", RATIONALS "Rationals", FORALL "ForAll", ASSUMING "Assuming",
    PART "Part", SPAN "Span", ALL "All", NEST "Nest", FOLD "Fold", MAP "Map", APPLY "Apply", SELECT "Select", RANGE "Range", LENGTH "Length",
    FIRST "First", LAST "Last", REST "Rest", JOIN "Join", APPEND "Append", REVERSE "Reverse", SORT "Sort", UNION "Union", TOTAL "Total",
    REPLACE_ALL "ReplaceAll", REPLACE_REPEATED "ReplaceRepeated", ASSOCIATION "Association", KEYS "Keys", VALUES "Values", LOOKUP "Lookup",
    ADD_TO "AddTo", SUBTRACT_FROM "SubtractFrom", TIMES_BY "TimesBy", DIVIDE_BY "DivideBy", INCREMENT "Increment", DECREMENT "Decrement",
    CLEAR "Clear", ATTRIBUTES "Attributes", SET_ATTRIBUTES "SetAttributes", MOD "Mod", QUOTIENT "Quotient", ABS "Abs", SIGN "Sign",
    FLOOR "Floor", CEILING "Ceiling", MAX "Max", MIN "Min", SQRT "Sqrt", EXP "Exp", LOG "Log", SIN "Sin", COS "Cos", TAN "Tan",
    ARCTAN "ArcTan", ARCSIN "ArcSin", SINH "Sinh", COSH "Cosh", TANH "Tanh", PI "Pi", E "E", I "I", DEGREE "Degree", INFINITY "Infinity",
    COMPLEX_INFINITY "ComplexInfinity", INDETERMINATE "Indeterminate", EULER_GAMMA "EulerGamma", GOLDEN_RATIO "GoldenRatio", CATALAN "Catalan",
    DERIVATIVE "Derivative", D "D", INTEGRATE "Integrate", SIMPLIFY "Simplify", EXPAND "Expand", FACTOR "Factor", SOLVE "Solve",
    N "N", PRINT "Print", OUT "Out", HEAD "Head", TO_STRING "ToString", STRING_LENGTH "StringLength", LEAF_COUNT "LeafCount",
    EVENQ "EvenQ", ODDQ "OddQ", INTEGERQ "IntegerQ", NUMBERQ "NumberQ", QUANTITY "Quantity", AROUND "Around", SOURCED "Sourced",
    CONDITIONAL "ConditionalExpression", UNDEFINED "Undefined", FAILED "$Failed", HOLDPARTIAL "HoldFirst", LOCAL "Local$", LIMITS "Limit", SLOTS "Slots$",
    REPEATED_NULL "RepeatedNull", LONGEST "Longest", SHORTEST "Shortest", PATTERN_SEQ "PatternSequence", ORDERLESS_SEQ "OrderlessPatternSequence",
    OPTIONS_PATTERN "OptionsPattern", KEY_VALUE_PATTERN "KeyValuePattern", OPTION_VALUE "OptionValue", OPTIONS "Options", SET_OPTIONS "SetOptions", DEFAULT "Default",
    UPSET_DELAYED "UpSetDelayed", TAGSET_DELAYED "TagSetDelayed", TAG_UNSET "TagUnset", UNSET "Unset", CLEAR_ALL "ClearAll", REMOVE "Remove",
    CLEAR_ATTRIBUTES "ClearAttributes", PROTECT "Protect", UNPROTECT "Unprotect", MESSAGE_NAME "MessageName", PRE_INCREMENT "PreIncrement", PRE_DECREMENT "PreDecrement",
    PRODUCT "Product", CHECK "Check", QUIET "Quiet", REPLACE "Replace", LATE "Late$", FIT "Fit$", FAIL "Fail$", NESTED "Nested$",
    COMPOSITION "Composition", RIGHT_COMPOSITION "RightComposition", IDENTITY "Identity",
    APPEND_TO "AppendTo", PREPEND_TO "PrependTo", ASSOCIATE_TO "AssociateTo", KEY_DROP_FROM "KeyDropFrom", PREPEND "Prepend", STRING_JOIN "StringJoin", KEY "Key",
    MISSING "Missing", UP_TO "UpTo", NONE "None",
    PRIMES "Primes", PIECEWISE "Piecewise", ASSUMPTIONS "$Assumptions",
    NOTHING "Nothing", SPLICE "Splice", GOTO "Goto", LABEL "Label", ABORT "Abort", CHECK_ABORT "CheckAbort", ABORT_PROTECT "AbortProtect", WITH_CLEANUP "WithCleanup", FORMAT "Format",
}
