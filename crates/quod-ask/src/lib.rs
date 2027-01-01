//! One line of text in, one page out: how it was read, the result with its grade, and cards that belong to it.
//!
//! ```
//! use quod_ask::{open, Context};
//! let mut brain = quod_bridge::session();
//! let mut asked = open("what is 15% of 80", &Context::default(), &mut brain);
//! assert_eq!(asked.page.answer.as_ref().unwrap().lines[0].text, "12");
//! // The rest of the page, one card at a time
//! while let Some(card) = asked.next(&mut brain, 100_000_000) {
//!     println!("{}", card.title);
//! }
//! ```
//!
//! Reading has a fixed order, written down in `read`. No reader may skip a word: a phrase has to fit the whole text.
//! Where two readings make sense the page says which one was taken and links to the other.
#![forbid(unsafe_code)]
mod abroad;
mod adapt;
mod aloud;
mod argue;
mod asks;
mod brain;
mod calc;
mod cards;
mod change;
mod claims;
mod curves;
mod depth;
mod everyday;
mod family;
mod fields;
mod found;
mod graph;
mod hand;
mod laws;
mod lines;
mod matrix;
mod methods;
mod notation;
pub use notation::{notation, Notation};
mod numbers;
mod page;
mod labels;
mod late;
mod plainly;
mod plots;
mod rates;
mod read;
mod roles;
pub use roles::{by_pattern, honest, left, lettered, plain, unsaid};
mod said;
pub use said::{braces, claimed, hint, never, off};
mod school;
mod sentences;
mod sets;
mod specimens;
pub use specimens::specimens;
mod story;
mod study;
mod suggest;
mod sums;
mod tales;
mod teller;
mod tally;
mod text;
mod told;
mod topics;
mod turns;
mod wording;
mod words;

pub use brain::Brain;
pub use graph::{card as graph, chart, image, settled, svg};
pub use hand::request;
pub use page::*;
pub use late::late;
/// What to say of a story in several sentences that nobody understood.
pub fn story(t: &str) -> Option<String> {
    let passed = || match tally::read(t) { tally::Heard::Refused(m) if !plain(t) => Some(m), _ => None };
    passed().or_else(|| story::unread(t)).or_else(|| tales::unread(t)).or_else(|| change::unread(t))
}
pub use told::told;
pub use plainly::{others, turned};
pub use teller::{By, Said};
pub use suggest::{close, otherwise, EXAMPLES};
pub use words::{doubtful, fits, known, nearest, respell, sure};

use cards::Task;
use std::collections::VecDeque;

/// What the text itself cannot say. The caller knows the date and the customs of the person asking.
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    /// year, month, day; without it "days until Christmas" is refused
    pub today: Option<(i32, u8, u8)>,
    /// 12/3/2024 is the 12th of March, not December 3rd
    pub day_first: bool,
    /// seconds since 1970, for the time at another place
    pub now: Option<i64>,
}
impl Context {
    /// From a language tag such as en-GB. Only the date order depends on it.
    pub fn of_locale(tag: &str, today: Option<(i32, u8, u8)>) -> Context {
        let tag = tag.to_ascii_lowercase().replace('_', "-");
        let tag = tag.split('.').next().unwrap_or("");
        Context { today, now: None, day_first: !matches!(tag, "" | "c" | "posix" | "en") && !tag.ends_with("-us") && !tag.ends_with("-ph") }
    }
}
/// Seconds since 1970.
pub fn utc_now() -> Option<i64> {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|t| t.as_secs() as i64)
}
/// The day in UTC, for a program that can ask nobody where it is.
pub fn utc_today() -> Option<(i32, u8, u8)> {
    utc_now().map(|s| utc_day(s.div_euclid(86400)))
}
/// From days since 1970, with years that start in March.
pub fn utc_day(days: i64) -> (i32, u8, u8) {
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    ((yoe + era * 400 + (m <= 2) as i64) as i32, m as u8, d as u8)
}
/// The way back: days since 1970.
pub fn day_number(y: i32, m: u8, d: u8) -> i64 {
    let (y, m, d) = (y as i64 - (m <= 2) as i64, m as i64, d as i64);
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}
/// A formula in school notation.
pub fn formula(text: &str) -> Option<quod_expr::Expr> {
    words::math(text)
}
/// A command in front of a formula in the language as its call: `solve Abs[x] < 3` is `Reduce[Abs[x] < 3, x]`.
pub fn coded(text: &str) -> Option<String> {
    asks::same::coded(text).map(|s| s.text)
}
/// The page of a curve with letters in it, `y = a x^2 + b x + c`, if the text is one.
pub fn family(text: &str) -> Option<Page> {
    Some(read::page(text, family::read(&words::tidy(text).0)?.ok()?).0)
}
/// A page whose first answer is there, and the cards still to come.
pub struct Asked {
    pub page: Page,
    tasks: VecDeque<Task>,
    cx: Context,
}
/// Read and answer the text. Cards that take longer are left for [`Asked::next`].
pub fn open(text: &str, cx: &Context, brain: &mut dyn Brain) -> Asked {
    let (page, tasks) = read::open(text, cx, brain);
    Asked { page, tasks, cx: *cx }
}
/// As [`open`] for one of many wordings of a question, and nothing if nobody understands this one. To say why, and what works
/// instead, takes longer than reading.
pub fn understood(text: &str, cx: &Context, brain: &mut dyn Brain) -> Option<Asked> {
    let (page, tasks) = read::page(text, read::alone(text, cx, brain)?);
    Some(Asked { page, tasks, cx: *cx })
}
/// How the text would be read, to be shown while it is typed. None where it isn't understood, or where saying so takes more
/// than `units` of work: half a computation could have ended in another reading.
pub fn reading(text: &str, cx: &Context, brain: &dyn Brain, units: u64) -> Option<Reading> {
    let mut b = brain.fresh();
    let (r, cut) = quod_num::work::limited(units, || read::find(text, cx, b.as_mut()));
    r.ok().filter(|_| cut.is_none()).map(|f| f.reading)
}
impl Asked {
    /// A page that is complete.
    pub fn done(page: Page) -> Asked {
        Asked { page, tasks: VecDeque::new(), cx: Context::default() }
    }
    /// The next card, computed with at most `units` of work (100 million are about a tenth of a second to a second), also
    /// added to the page. None when the page is complete. A card that cannot be made in that is left out.
    pub fn next(&mut self, brain: &mut dyn Brain, units: u64) -> Option<&Card> {
        while let Some(t) = self.tasks.pop_front() {
            self.page.more = !self.tasks.is_empty();
            let (card, _) = quod_num::work::limited(units, || t.run(&self.cx, brain));
            if let Some(c) = card {
                self.page.cards.push(c);
                return self.page.cards.last();
            }
        }
        None
    }
    /// Compute everything that is left.
    pub fn finish(mut self, brain: &mut dyn Brain) -> Page {
        while self.next(brain, 300_000_000).is_some() {}
        self.page
    }
}
