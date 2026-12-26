fn main() {
    std::thread::Builder::new().stack_size(1 << 29).spawn(|| {
        for l in std::io::stdin().lines() {
            let l = l.unwrap();
            let mut k = quod_bridge::session();
            match quod_bridge::reply::reply(&mut k, &l) {
                Ok(r) => println!("{l}\n    {} [{:?}] if {:?} ; {:?} ; {}", r.shown(), r.grade, r.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>(), r.notes, r.reason),
                Err(e) => println!("{l}\n    ERR {e}"),
            }
        }
    }).unwrap().join().unwrap();
}
