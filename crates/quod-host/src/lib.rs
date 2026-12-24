//! From the lists of all areas to everything people see. Nothing here names an area.
#![forbid(unsafe_code)]
pub mod claims;
pub mod draw;
pub mod gate;
pub mod help;
pub mod layout;
pub mod link;
mod model;
pub mod page;
pub mod read;
pub mod shelf;
pub mod solve;
pub mod table;

use quod_kernel::{Kernel, Registry};
use std::sync::Arc;

/// Files and packs, if the setting the program runs in allows any. A browser fetches, the command line reads a folder, a
/// saved notebook has what it used inside.
pub trait World: Send + Sync {
    /// The bytes, or a sentence why not.
    fn pack(&self, name: &str) -> Result<Arc<[u8]>, String>;
    /// A chart or a graph as an SVG file. Drawings of areas need no help from here.
    fn svg(&self, _: &quod_expr::Expr) -> Result<String, String> {
        Err("There is nothing here that could draw this".into())
    }
    /// Where random numbers start. The page says it, so that the same ones can be had again.
    fn seed(&self) -> u64 {
        1
    }
}
pub struct Nowhere;
impl World for Nowhere {
    fn pack(&self, name: &str) -> Result<Arc<[u8]>, String> {
        Err(format!("The data {name} is not in this program"))
    }
}
/// All doors of one set of areas.
pub struct System {
    pub reader: read::Reader,
    pub registry: Arc<Registry>,
    /// Areas that could not be used, with the reason. The others work. The gate does not let such a program pass.
    pub left_out: Vec<(&'static str, String)>,
}
impl System {
    /// `settled`: words with two meanings, `word <tab> area taken <tab> area left <tab> reason`. `reviewed`: who has read
    /// which entry as it is now, `area <tab> signature <tab> reader`.
    ///
    /// Two areas that want the same name, or one that needs a kind of an area that is not there, do not stop the program:
    /// the later one is left out, and `left_out` says why. The error is for the case that nothing works.
    pub fn new(areas: &[&'static quod_area::Area], settled: &str, reviewed: &str, world: Arc<dyn World>) -> Result<System, String> {
        let (mut areas, mut left_out) = (areas.to_vec(), vec![]);
        loop {
            let one = || -> Result<_, table::Bad> {
                let table = Arc::new(table::Table::new(&areas, reviewed)?);
                let registry = link::registry(&table, world.clone(), None)?;
                Ok((read::Reader::new(table, settled)?, registry))
            };
            match one() {
                Ok((reader, registry)) => return Ok(System { reader, registry, left_out }),
                Err(b) if areas.iter().any(|a| a.name == b.area) => {
                    areas.retain(|a| a.name != b.area);
                    left_out.push((b.area, b.text));
                }
                Err(b) => return Err(format!("{}: {}", b.area, b.text)),
            }
        }
    }
    /// The functions of the areas without their wordings, for who asks in the language: it is there in half the time.
    pub fn functions(areas: &[&'static quod_area::Area], reviewed: &str, world: Arc<dyn World>) -> Result<Arc<quod_kernel::Registry>, String> {
        let said = |b: table::Bad| format!("{}: {}", b.area, b.text);
        link::registry(&Arc::new(table::Table::new(areas, reviewed).map_err(said)?), world, None).map_err(said)
    }
    pub fn kernel(&self) -> Kernel {
        session(&self.registry)
    }
    pub fn ask(&self, q: &str) -> page::Page {
        page::ask(&self.reader, &mut self.kernel(), q)
    }
}
/// The host is the owner of a session, as the command line is: it makes the kernel that answers a question, and nothing
/// inside an answer makes another.
fn session(r: &std::sync::Arc<quod_kernel::Registry>) -> Kernel {
    Kernel::new(r.clone())
}
