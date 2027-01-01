//! quod-nb: convert, run and pack notebooks from the command line.
#![forbid(unsafe_code)]
use quod_notebook::engine::{reader, Quod};
use quod_notebook::{export, import, pack, write, Action, Evaluator, Notebook, Outputs, Reply, Session};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const HELP: &str = "quod-nb: notebooks from the command line

  quod-nb run IN [-o OUT]        run every cell; --time N allows each step N seconds (60)
  quod-nb convert IN -o OUT      change the format, by the ending of OUT
  quod-nb pack IN -o OUT.html    one page with the engine inside (needs --web web)
  quod-nb strip IN [-o OUT]      remove the outputs

IN may be .quod .nb .wl .m .ipynb .md or a packed .html.
OUT may be .quod .md .tex .ipynb .html (a page to read) or .wl.
Without -o the result is written to the terminal.";

fn main() {
    if let Err(m) = roomy(go).join().unwrap_or_else(|_| std::process::exit(3)) {
        eprintln!("{m}");
        std::process::exit(1);
    }
}
/// Deep recursion in the parser and the engine needs room.
fn roomy<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> std::thread::JoinHandle<T> {
    std::thread::Builder::new().stack_size(1 << 30).spawn(f).expect("thread")
}
/// An engine that can be left behind: a computation can't be interrupted from outside, so
/// one that takes too long goes on in its thread until the program ends.
struct Worker(Sender<Option<String>>, Receiver<Reply>);
impl Worker {
    fn new() -> Worker {
        let ((ask, asked), (tell, told)) = (channel::<Option<String>>(), channel());
        roomy(move || {
            let mut e = Quod { cx: quod_ask::Context { today: quod_ask::utc_today(), now: quod_ask::utc_now(), ..Default::default() }, ..Default::default() };
            for t in asked {
                let r = match t {
                    Some(t) => e.ask(&t),
                    None => {
                        e.reset();
                        Reply::default()
                    }
                };
                if tell.send(r).is_err() {
                    return;
                }
            }
        });
        Worker(ask, told)
    }
}
/// Run every cell afresh. What the file says about earlier runs is not trusted.
fn run(n: Notebook, seconds: u64) -> Session {
    let mut s = Session::new(n.without_outputs(), reader);
    let mut w = Worker::new();
    s.request_all();
    while let Some(a) = s.next_action() {
        let _ = w.0.send(if let Action::Ask { text, .. } = a { Some(text) } else { None });
        match w.1.recv_timeout(Duration::from_secs(seconds)) {
            Ok(r) => s.reply(r),
            Err(e) => {
                let why = match e {
                    std::sync::mpsc::RecvTimeoutError::Timeout => format!("Stopped, because it took longer than {seconds} s. Use --time to allow more"),
                    _ => "The engine failed on this cell. Please report it".into(),
                };
                let left = s.waiting().to_vec();
                w = Worker::new();
                s.lost(Some(&why));
                let left: Vec<&str> = left.iter().map(String::as_str).filter(|i| s.notebook().find(i).is_some_and(|k| s.notebook().cells[k].outputs.is_empty())).collect();
                s.request(&left, false);
            }
        }
    }
    s
}
fn go() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut opt = |f: &str| -> Option<String> {
        let k = args.iter().position(|a| a == f).filter(|k| k + 1 < args.len())?;
        args.remove(k);
        Some(args.remove(k))
    };
    let (out, web) = (opt("-o"), opt("--web").unwrap_or("web".into()));
    let seconds = opt("--time").map_or(Ok(60), |t| t.parse().map_err(|_| format!("--time needs a whole number of seconds, not {t}")))?;
    let [cmd, file] = &args[..] else {
        println!("{HELP}");
        return Ok(());
    };
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("Can't read {}: {e}", p.display()));
    let text = |p: &Path| String::from_utf8(read(p)?).map_err(|_| format!("{} is not text", p.display()));
    let r = import(file, &text(Path::new(file))?)?;
    r.notes.iter().for_each(|n| eprintln!("note: {n}"));
    let n = r.notebook;
    let ext = |o: &Option<String>| o.as_ref().and_then(|o| o.rsplit_once('.')).map_or("quod".to_string(), |x| x.1.to_lowercase());
    let page = match cmd.as_str() {
        "strip" => write(&n, Outputs::Omit),
        "run" | "convert" => {
            let mut s = if cmd == "run" { run(n, seconds) } else { Session::new(n, reader) };
            if cmd == "run" {
                let bad = s.notebook().cells.iter().flat_map(|c| c.outputs.iter().filter_map(move |o| Some((c, o.error.as_ref()?))));
                bad.for_each(|(c, e)| eprintln!("{}: {e}", c.id));
            }
            let n = match ext(&out).as_str() {
                "quod" => s.notebook().clone(),
                "ipynb" | "wl" | "m" | "wls" => s.report_in_order(),
                _ => s.report(),
            };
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
            let inside = |folder: &str, end: &str| { let mut v: Vec<_> = std::fs::read_dir(w.join(folder)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == end)).collect(); v.sort(); v };
            let parts = inside("parts", "part").iter().map(|p| format!("parts/{}", p.file_name().unwrap_or_default().to_string_lossy())).collect::<Vec<_>>();
            let engine = pack::ENGINE.iter().copied().chain(parts.iter().map(String::as_str)).map(|f| Ok(format!("{f} {}", pack::base64(&read(&w.join(f))?)))).collect::<Result<Vec<_>, String>>()?.join("\n");
            // Which of the tables the notebook will want nobody knows here, so all of them go along
            let packs = inside("packs", "pack").iter().map(|p| Ok(format!("{} {}", p.file_stem().unwrap_or_default().to_string_lossy(), pack::squeeze(&read(p)?)))).collect::<Result<Vec<_>, String>>()?;
            let all = |v: &[&str]| v.iter().map(|f| text(&w.join(f))).collect::<Result<Vec<_>, _>>().map(|v| v.join("\n"));
            let (shell, style, app) = (text(&w.join("notebook.html"))?, all(&pack::STYLES)?, all(&pack::SCRIPTS)?);
            pack::single_file(&n, &pack::Parts { shell: &shell, style: &style, app: &app, engine: &engine, packs: &packs.join("\n") })?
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
