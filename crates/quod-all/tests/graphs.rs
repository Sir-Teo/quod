//! What is no graph is none for any operation on graphs: `EdgeCount[NestGraph[f, 1, 3]]` was once 2.
use quod_kernel::Kernel;

#[test]
fn an_unknown_call_is_no_graph() {
    let s = quod_all::shared();
    let area = quod_all::AREAS.iter().find(|a| a.name == "graphs").expect("the area is there");
    let (mut tried, mut bad) = (0, vec![]);
    for e in area.all() {
        let sig = e.signature();
        let Some((head, rest)) = sig.split_once('[') else { continue };
        let Some((inside, _)) = rest.rsplit_once("] ->") else { continue };
        let sorts: Vec<&str> = inside.split(", ").filter(|p| !p.contains(" -> ") && !p.contains('=')).filter_map(|p| p.split(": ").nth(1)).collect();
        if !sorts.contains(&"Graph") || head == "GraphQ" { continue }
        let args: Vec<&str> = sorts.iter().map(|k| match *k { "Graph" => "mystery[7]", "Integer" => "2", "Variable" => "x", "List" => "{1}", "Text" => "\"a\"", _ => "1" }).collect();
        let call = format!("{head}[{}]", args.join(", "));
        let mut k: Kernel = s.kernel();
        let out = quod_all::reply(&mut k, &call, &Default::default()).map(|t| t.reply.shown());
        tried += 1;
        // Handed back with the unknown call still in it, or refused in words
        if let Ok(t) = out { if !t.contains("mystery[7]") && !t.contains("needs") && !t.contains("graph") { bad.push(format!("{call} gives {t}")) } }
    }
    assert!(tried > 90, "{tried}");
    assert_eq!(bad, Vec::<String>::new());
}
