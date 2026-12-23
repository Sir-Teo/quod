//! The C interface. Text is UTF-8; a result is a little-endian u32 length and that many
//! bytes, valid until the next call. The same convention as quod-wasm.
//!
//! Names that a host can find are what `unsafe_code` forbids: two of them could collide. There is no `unsafe` here.
#![allow(unsafe_code)]
use crate::host::Host;
use std::cell::RefCell;
thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host::new());
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
/// Reserve n bytes for the next input and return where to write them.
#[no_mangle]
pub extern "C" fn nb_input(n: usize) -> *mut u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(n, 0);
        b.as_mut_ptr()
    })
}
fn send(t: String) -> *const u8 {
    OUTPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.extend_from_slice(&(t.len() as u32).to_le_bytes());
        b.extend_from_slice(t.as_bytes());
        b.as_ptr()
    })
}
/// Run the JSON command in the input.
#[no_mangle]
pub extern "C" fn nb_call() -> *const u8 {
    let t = INPUT.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned());
    send(HOST.with(|h| h.borrow_mut().call(&t)))
}
/// Compress the bytes in the input for a single-file page.
#[no_mangle]
pub extern "C" fn nb_squeeze() -> *const u8 {
    send(INPUT.with(|b| crate::pack::squeeze(&b.borrow())))
}
