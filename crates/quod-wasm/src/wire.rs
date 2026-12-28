//! The functions a host finds by name.
//!
//! Such names are what `unsafe_code` forbids: two of them could collide. The one `unsafe` here introduces what the page lends.
#![allow(unsafe_code)]
use quod_all::{door::{open, pull, reading}, shared};
use quod_ask::{Asked, Context};
use quod_bridge::beside::stale;
use quod_engine::answer::preview;
use quod_graphics::{draw, Options, Request, Theme};
use quod_graphics::scene::esc;
use quod_host::shelf::Shelf;
use quod_kernel::Kernel;
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::Arc;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// Seconds since any fixed moment. The page gives this function with the module; WebAssembly itself has no clock.
    safe fn quod_now() -> f64;
    /// Puts the pack with this name (docs/AREAS.md) where `quod_input` says, as it lies beside the page. If it is not to be
    /// had, the page breaks off here and says so.
    safe fn quod_pack(name: *const u8, len: usize);
}
fn fetch(name: &str) -> Vec<u8> {
    quod_pack(name.as_ptr(), name.len());
    INPUT.with(|b| std::mem::take(&mut *b.borrow_mut()))
}

thread_local! {
    static KERNEL: RefCell<Kernel> = {
        quod_num::work::set_clock(|| quod_now());
        quod_area::pack::set_fetch(fetch);
        RefCell::new(kernel())
    };
    /// The files that somebody has chosen for this page. A calculation may read these and nothing else, and they stay in the
    /// memory of the page.
    static LENT: Arc<Shelf> = {
        let mut s = Shelf::new("Choose it with “Open a file” or drop it on the page");
        s.clock = Some(|| quod_now());
        Arc::new(s)
    };
    static PAGE: RefCell<Option<Asked>> = const { RefCell::new(None) };
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
fn kernel() -> Kernel {
    let mut k = shared().kernel();
    LENT.with(|l| k.lend_outside(l.clone()));
    k
}
/// Lend the page's calculations a file: its name, a line feed, and the bytes. Without bytes behind the name, and without the
/// line feed, the file is taken back.
#[no_mangle]
pub extern "C" fn quod_lend() {
    let b = INPUT.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let end = b.iter().position(|c| *c == b'\n');
    let name = String::from_utf8_lossy(&b[..end.unwrap_or(b.len())]).into_owned();
    LENT.with(|l| match end { Some(k) => l.put(&name, b[k + 1..].to_vec()), None => l.take(&name) });
}
/// Reserve n bytes for the next input and return where to write them.
#[no_mangle]
pub extern "C" fn quod_input(n: usize) -> *mut u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(n, 0);
        b.as_mut_ptr()
    })
}
fn say(g: impl FnOnce(&str) -> String) -> *const u8 {
    let text = INPUT.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned());
    let out = g(&text);
    OUTPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.extend_from_slice(&(out.len() as u32).to_le_bytes());
        b.extend_from_slice(out.as_bytes());
        b.as_ptr()
    })
}
/// Answer the input, which begins with a line as for `quod_ask`. Definitions persist between calls.
#[no_mangle]
pub extern "C" fn quod_answer() -> *const u8 {
    say(|q| {
        KERNEL.with(|k| {
            let mut k = k.borrow_mut();
            k.explain(true);
            let (cx, q) = question(q);
            let r = quod_all::reply(&mut k, q, &cx);
            quod_all::json(q, &k, r)
        })
    })
}
/// Records from a notebook file, one on each line: `[true, false]` says which are out of date.
#[no_mangle]
pub extern "C" fn quod_stale() -> *const u8 {
    say(|q| KERNEL.with(|k| format!("[{}]", q.lines().map(|l| stale(&k.borrow(), l).to_string()).collect::<Vec<_>>().join(","))))
}
/// The functions of the areas, `[["CirclePlot", "CirclePlot[r]", "what it does"], ...]`, for suggestions in the notebook.
#[no_mangle]
pub extern "C" fn quod_names() -> *const u8 {
    say(|_| format!("[{}]", quod_all::door::functions(shared()).iter().map(|f| format!("[{}]", f.iter().map(|t| esc(t)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",")))
}
/// The first line of a question for `quod_ask` is the date and the language of the person asking, and the seconds since
/// 1970 if they are known, as in `2026-12-31 en-GB 1798700000`; the question follows. A fourth word is how many seconds the
/// answer to a cell may take, 10 without one; a page that does not say the time writes `-` for it.
fn question(q: &str) -> (Context, &str) {
    let (head, text) = q.split_once('\n').unwrap_or(("", q));
    let mut word = head.split(' ');
    let (date, tag, now) = (word.next().unwrap_or(""), word.next().unwrap_or(""), word.next().and_then(|t| t.parse().ok()));
    let n: Vec<&str> = date.split('-').collect();
    quod_bridge::reply::allow(word.next().and_then(|t| t.parse().ok()).unwrap_or(10));
    LENT.with(|l| l.now.store(now.unwrap_or(0), Ordering::Relaxed));
    let today = if let [y, m, d] = n[..] { y.parse().ok().zip(m.parse().ok()).zip(d.parse().ok()).map(|((y, m), d)| (y, m, d)) } else { None };
    (Context { now, ..Context::of_locale(tag, today) }, text)
}
/// Read a question in everyday words and answer it with a page (docs/ASK.md). The slow cards come from `quod_ask_next`.
#[no_mangle]
pub extern "C" fn quod_ask() -> *const u8 {
    say(|q| {
        let (cx, text) = question(q);
        KERNEL.with(|e| {
            let a = open(shared(), text, &cx, &mut *e.borrow_mut()).0;
            let out = a.page.json();
            PAGE.with(|p| *p.borrow_mut() = Some(a));
            out
        })
    })
}
/// The next card of the page, with at most `millions` of units of work; 100 are up to about a second. The reply is
/// `{"card": ..., "more": ...}`, where a card of null says that the page is complete.
#[no_mangle]
pub extern "C" fn quod_ask_next(millions: u32) -> *const u8 {
    say(|_| {
        KERNEL.with(|e| {
            PAGE.with(|p| {
                let mut p = p.borrow_mut();
                let card = p.as_mut().and_then(|a| a.next(&mut *e.borrow_mut(), millions as u64 * 1_000_000).map(|c| c.json()));
                format!("{{\"card\":{},\"more\":{}}}", card.as_deref().unwrap_or("null"), card.is_some() && p.as_ref().is_some_and(|a| a.page.more))
            })
        })
    })
}
/// How `quod_ask` would read the same input, for showing it while somebody types: `{"reading": ...}`, or null where the text
/// isn't understood yet or takes more than about a twentieth of a second.
#[no_mangle]
pub extern "C" fn quod_ask_reading() -> *const u8 {
    say(|q| {
        let (cx, text) = question(q);
        let r = KERNEL.with(|e| reading(shared(), text, &cx, &*e.borrow(), 10_000_000));
        format!("{{\"reading\":{}}}", r.map_or("null".into(), |r| r.json()))
    })
}
/// A handle of a picture was dragged. The first line of the input is its number and the place in the markup, `0 120.5 88`, or
/// for a slider its number and the new value, `1 2.5 0`; the `source` of the card follows. The reply is `{"card": ..., "reading":
/// "...", "query": "...", "call": "..."}`: the picture as it is now, what it shows in words, how to ask for a page about that,
/// and the call that draws it; or `{"error": "..."}`.
#[no_mangle]
pub extern "C" fn quod_pull() -> *const u8 {
    say(|q| {
        let (head, source) = q.split_once('\n').unwrap_or((q, ""));
        let mut n = head.split(' ').map(|n| n.parse::<f64>().ok().filter(|x| x.is_finite()));
        let (Some(Some(k)), Some(Some(x)), Some(Some(y))) = (n.next(), n.next(), n.next()) else { return "{\"error\":\"This names no place\"}".into() };
        match KERNEL.with(|own| pull(shared(), &own.borrow(), source, k as usize, [x, y], head.ends_with(" draft"))) {
            Ok(p) => format!("{{\"card\":{},\"reading\":{},\"query\":{},\"call\":{},\"draft\":{}}}", p.card.json(), esc(&p.says), esc(&p.query), esc(&p.call), p.draft),
            Err(m) => format!("{{\"error\":{}}}", esc(&m)),
        }
    })
}
/// An input of a card was moved or a button in it pressed. The first line of the input is the number of the button or nothing,
/// the next ones are the letters and their values, `a\t3.5`, then stand an empty line and the `source` of the card. The reply
/// is `{"card": ...}`, or `{"error": "..."}` if the value cannot be one.
#[no_mangle]
pub extern "C" fn quod_turn() -> *const u8 {
    say(|q| {
        let (head, source) = q.split_once("\n\n").unwrap_or(("", q));
        let mut lines = head.split('\n');
        let press = lines.next().and_then(|t| t.parse().ok());
        let set: Vec<(&str, &str)> = lines.filter_map(|l| l.split_once('\t')).collect();
        match KERNEL.with(|own| quod_all::door::turn(shared(), &own.borrow(), source, &set, press)) {
            Ok(c) => format!("{{\"card\":{}}}", c.json()),
            Err(m) => format!("{{\"error\":{}}}", esc(&m)),
        }
    })
}
/// The page that was asked for last, with all its cards, as a document: the input is `html`, `md`, `tex` or `quod`, and the
/// reply `{"text": "..."}`.
#[no_mangle]
pub extern "C" fn quod_report() -> *const u8 {
    say(|q| PAGE.with(|p| match p.borrow().as_ref().map(|a| quod_all::report::text(&a.page, q)) {
        Some(Ok(t)) => format!("{{\"text\":{}}}", esc(&t)),
        Some(Err(m)) => format!("{{\"error\":{}}}", esc(&m)),
        None => "{\"error\":\"Nothing has been asked yet\"}".into(),
    }))
}
/// Draw a picture again. The first line of the input is the window `x0 x1 y0 y1` and the size in pixels, or only the size;
/// the picture follows in the language, as a scene names it in `source`. The reply is `{"scene": ...}`, or `{"svg": "..."}` if
/// `svg` isn't 0, or `{"error": "..."}`.
#[no_mangle]
pub extern "C" fn quod_plot(svg: u32) -> *const u8 {
    say(|q| {
        let (head, source) = q.split_once('\n').unwrap_or(("", q));
        let n: Vec<f64> = head.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let mut r = Request { draft: head.ends_with("draft"), ..Request::default() };
        match n[..] {
            [a, b, c, d, w, h] => (r.x, r.y, r.width, r.height) = (Some((a, b)), Some((c, d)), w, h),
            [w, h] => (r.width, r.height) = (w, h),
            _ => {}
        }
        let (w, h) = (r.width, r.height);
        let own = KERNEL.with(|k| k.borrow().fork());
        match quod_expr::parse(source).map_err(|e| e.msg).and_then(|e| draw(&e, &Request { help: quod_ask::request(&own).help, ..r })) {
            Ok(s) if svg != 0 => format!("{{\"svg\":{}}}", esc(&s.svg(&Options { width: if w > 0.0 { w } else { 720.0 }, height: if h > 0.0 { h } else { 460.0 }, theme: Theme::Light, ..Options::default() }))),
            Ok(s) => format!("{{\"scene\":{}}}", s.json()),
            Err(m) => format!("{{\"error\":{}}}", esc(&m)),
        }
    })
}
/// How the input would be read, without computing anything.
#[no_mangle]
pub extern "C" fn quod_preview() -> *const u8 {
    say(preview)
}
/// What a call gives, as text, beside the session: it neither sees nor changes `%` and the numbers of the lines. For the
/// fields of a sheet of exercises. The reply is `{"value": "..."}`, or `{"value": null}` if there is none.
#[no_mangle]
pub extern "C" fn quod_value() -> *const u8 {
    say(|q| KERNEL.with(|k| format!("{{\"value\":{}}}", quod_all::value(&k.borrow(), q).map_or("null".into(), |v| esc(&v)))))
}
/// Forget every definition.
#[no_mangle]
pub extern "C" fn quod_reset() {
    KERNEL.with(|k| *k.borrow_mut() = kernel());
    PAGE.with(|p| *p.borrow_mut() = None);
}
