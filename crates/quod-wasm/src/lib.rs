//! A four-function C interface for hosts that load the engine as WebAssembly.
//! Strings cross the boundary as UTF-8. A returned pointer addresses a little-endian
//! u32 length followed by that many bytes, valid until the next call.
#![deny(unsafe_code)]
mod wire;
