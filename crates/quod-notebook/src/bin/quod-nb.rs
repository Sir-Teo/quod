//! quod-nb: convert, run and pack notebooks from the command line.
use quod_notebook::engine::{reader, QuodEngine};
use quod_notebook::{export, import, pack, write, Outputs, Session};
use std::path::Path;

const HELP: &str = "quod-nb: notebooks from the command line

  quod-nb run IN [-o OUT]        run every cell that is out of date
  quod-nb convert IN -o OUT      change the format, by the ending of OUT
  quod-nb pack IN -o OUT.html    one page with the engine inside (needs --web web)
  quod-nb strip IN [-o OUT]      remove the outputs

IN may be .quod .nb .wl .m .ipynb .md or a packed .html.
OUT may be .quod .md .tex .ipynb .html (a page to read) or .wl.
Without -o the result is written to the terminal.";

fn main() {
    // Deep recursion in the engine needs room
    let t = std::thread::Builder::new().stack_size(1 << 30).spawn(go).expect("thread");
    match t.join() {
        Ok(Ok(())) => {}
        Ok(Err(m)) => {
            eprintln!("{m}");
            std::process::exit(1);
        }
        Err(_) => std::process::exit(3),
    }
}
fn go() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut opt = |f: &str| -> Option<String> {
        let k = args.iter().position(|a| a == f).filter(|k| k + 1 < args.len())?;
        args.remove(k);
        Some(args.remove(k))
    };
    let (out, web) = (opt("-o"), opt("--web").unwrap_or("web".into()));
    let [cmd, file] = &args[..] else {
        println!("{HELP}");
        return Ok(());
    };
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("Can't read {}: {e}", p.display()));
    let text = |p: &Path| String::from_utf8(read(p)?).map_err(|_| format!("{} is not text", p.display()));
    let r = import(file, &text(Path::new(file))?)?;
    r.notes.iter().for_each(|n| eprintln!("note: {n}"));
    let mut n = r.notebook;
    let ext = |o: &Option<String>| o.as_ref().and_then(|o| o.rsplit_once('.')).map_or("quod".to_string(), |x| x.1.to_lowercase());
    let page = match cmd.as_str() {
        "strip" => write(&n, Outputs::Omit),
        "run" | "convert" => {
            if cmd == "run" {
                let mut s = Session::new(n, reader);
                s.request_all();
                s.run_with(&mut QuodEngine::default(), || true);
                n = s.notebook().clone();
                let bad = n.cells.iter().flat_map(|c| c.outputs.iter().filter_map(move |o| Some((c, o.error.as_ref()?))));
                bad.for_each(|(c, e)| eprintln!("{}: {e}", c.id));
            }
            match ext(&out).as_str() {
                "quod" => write(&n, Outputs::Keep),
                "md" | "markdown" => export::to_markdown(&n),
                "tex" => export::to_latex(&n),
                "ipynb" => export::to_ipynb(&n),
                "html" | "htm" => export::to_html(&n),
                "wl" | "m" | "wls" => export::to_wl(&n),
                e => return Err(format!("I can't write .{e} files")),
            }
        }
        "pack" => {
            let w = Path::new(&web);
            let (core, engine) = (pack::squeeze(&read(&w.join("notebook.wasm"))?), pack::squeeze(&read(&w.join("quod.wasm"))?));
            let (shell, style, app) = (text(&w.join("notebook.html"))?, text(&w.join("notebook.css"))?, text(&w.join("notebook.js"))?);
            pack::single_file(&n, &pack::Parts { shell: &shell, style: &style, app: &app, core: &core, engine: &engine })?
        }
        c => return Err(format!("Unknown command {c}\n\n{HELP}")),
    };
    match out {
        Some(o) => std::fs::write(&o, page).map_err(|e| format!("Can't write {o}: {e}")),
        None => {
            print!("{page}");
            Ok(())
        }
    }
}
