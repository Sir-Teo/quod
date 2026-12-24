//! The list of areas, and which person has read what in them. It is a crate of its own because the program is built with it
//! twice: once to work out the index of all areas, and once to be asked.
#![forbid(unsafe_code)]
include!(concat!(env!("OUT_DIR"), "/areas.rs"));
