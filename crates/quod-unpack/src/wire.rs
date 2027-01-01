//! What web/unpack.js calls. There is no `unsafe` here; names that a host can find are what `unsafe_code` forbids, as two of
//! them could collide.
#![allow(unsafe_code)]
use crate::Unpack;
use std::cell::RefCell;
thread_local! {
    static ALL: RefCell<Unpack> = RefCell::default();
}
/// Room for `n` more bytes of the file: where to write them.
#[no_mangle]
pub extern "C" fn room(n: usize) -> *mut u8 {
    ALL.with(|u| {
        let held = &mut u.borrow_mut().held;
        let had = held.len();
        held.resize(had + n, 0);
        held[had..].as_mut_ptr()
    })
}
/// Unpacks what can be unpacked of the next piece: how many bytes of the module, or 0 if more of the file is needed.
#[no_mangle]
pub extern "C" fn block() -> usize {
    ALL.with(|u| u.borrow_mut().block().unwrap_or(0))
}
/// Where the module stands, as far as it is there.
#[no_mangle]
pub extern "C" fn module() -> *const u8 {
    ALL.with(|u| u.borrow().out.as_ptr())
}
/// The whole length of the module if all of it is there, and else 0.
#[no_mangle]
pub extern "C" fn done() -> usize {
    ALL.with(|u| if u.borrow().is_done() { u.borrow().out.len() } else { 0 })
}
