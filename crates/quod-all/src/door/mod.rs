//! One line of text in, one page out, for the web page and the command line. The areas read first. What they do not
//! understand goes to the older readers of `quod-ask`, until each of these is an area as well. Both give the same kind of
//! page (docs/ASK.md).
//! - `order.rs`: who is asked, in which order;
//! - `pictures.rs`: what is looked at, and dragged or turned;
//! - `page.rs`: how the page of an area looks;
//! - `told.rs`: what a name of the language means.
mod order;
mod page;
mod pictures;
mod told;
pub use order::{functions, is_area, open, part, reading, small, stepwise, By, day};
pub use page::reason;
pub use told::{characters, page as told};
pub use pictures::{drawn, look, look_in, picture, pull, turn, Pulled, WIDTH};
