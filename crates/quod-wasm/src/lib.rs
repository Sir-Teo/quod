//! A small C interface for hosts that load the engine as WebAssembly.
//! Strings cross the boundary as UTF-8. A returned pointer addresses a little-endian
//! u32 length followed by that many bytes, valid until the next call.
use quod_ask::{open, reading, Asked, Context};
use quod_engine::answer::{answer, preview, to_json};
use quod_engine::Engine;
use quod_graphics::{draw, Options, Request, Theme};
use quod_graphics::scene::esc;
use std::cell::RefCell;

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
    static PAGE: RefCell<Option<Asked>> = const { RefCell::new(None) };
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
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
fn reply(g: impl FnOnce(&str) -> String) -> *const u8 {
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
/// Answer the input. Definitions persist between calls.
#[no_mangle]
pub extern "C" fn quod_answer() -> *const u8 {
    reply(|q| ENGINE.with(|e| to_json(q, &answer(&mut e.borrow_mut(), q))))
}
/// The first line of a question for `quod_ask` is the date and the language of the person asking, as in `2026-12-31 en-GB`;
/// the question follows.
fn question(q: &str) -> (Context, &str) {
    let (head, text) = q.split_once('\n').unwrap_or(("", q));
    let (date, tag) = head.split_once(' ').unwrap_or((head, ""));
    let n: Vec<&str> = date.split('-').collect();
    let today = if let [y, m, d] = n[..] { y.parse().ok().zip(m.parse().ok()).zip(d.parse().ok()).map(|((y, m), d)| (y, m, d)) } else { None };
    (Context::of_locale(tag, today), text)
}
/// Read a question in everyday words and answer it with a page (docs/ASK.md). The slow cards come from `quod_ask_next`.
#[no_mangle]
pub extern "C" fn quod_ask() -> *const u8 {
    reply(|q| {
        let (cx, text) = question(q);
        ENGINE.with(|e| {
            let a = open(text, &cx, &mut *e.borrow_mut());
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
    reply(|_| {
        ENGINE.with(|e| {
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
    reply(|q| {
        let (cx, text) = question(q);
        let r = ENGINE.with(|e| reading(text, &cx, &*e.borrow(), 10_000_000));
        format!("{{\"reading\":{}}}", r.map_or("null".into(), |r| r.json()))
    })
}
/// Draw a picture again. The first line of the input is the window `x0 x1 y0 y1` and the size in pixels, or only the size;
/// the picture follows in the language, as a scene names it in `source`. The reply is `{"scene": ...}`, or `{"svg": "..."}` if
/// `svg` isn't 0, or `{"error": "..."}`.
#[no_mangle]
pub extern "C" fn quod_plot(svg: u32) -> *const u8 {
    reply(|q| {
        let (head, source) = q.split_once('\n').unwrap_or(("", q));
        let n: Vec<f64> = head.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let mut r = Request::default();
        match n[..] {
            [a, b, c, d, w, h] => (r.x, r.y, r.width, r.height) = (Some((a, b)), Some((c, d)), w, h),
            [w, h] => (r.width, r.height) = (w, h),
            _ => {}
        }
        let (w, h) = (r.width, r.height);
        match quod_expr::parse(source).map_err(|e| e.msg).and_then(|e| draw(&e, &r)) {
            Ok(s) if svg != 0 => format!("{{\"svg\":{}}}", esc(&s.svg(&Options { width: if w > 0.0 { w } else { 720.0 }, height: if h > 0.0 { h } else { 460.0 }, theme: Theme::Light, ..Options::default() }))),
            Ok(s) => format!("{{\"scene\":{}}}", s.json()),
            Err(m) => format!("{{\"error\":{}}}", esc(&m)),
        }
    })
}
/// How the input would be read, without computing anything.
#[no_mangle]
pub extern "C" fn quod_preview() -> *const u8 {
    reply(preview)
}
/// Forget every definition.
#[no_mangle]
pub extern "C" fn quod_reset() {
    ENGINE.with(|e| *e.borrow_mut() = Engine::new());
    PAGE.with(|p| *p.borrow_mut() = None);
}
