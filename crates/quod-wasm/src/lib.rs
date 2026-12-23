//! A four-function C interface for hosts that load the engine as WebAssembly.
//! Strings cross the boundary as UTF-8. A returned pointer addresses a little-endian
//! u32 length followed by that many bytes, valid until the next call.
use quod_engine::answer::{answer, preview, to_json};
use quod_engine::Engine;
use std::cell::RefCell;

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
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
/// How the input would be read, without computing anything.
#[no_mangle]
pub extern "C" fn quod_preview() -> *const u8 {
    reply(preview)
}
/// Forget every definition.
#[no_mangle]
pub extern "C" fn quod_reset() {
    ENGINE.with(|e| *e.borrow_mut() = Engine::new());
}
