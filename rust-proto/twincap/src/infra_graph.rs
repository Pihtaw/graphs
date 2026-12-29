// infra_graph.rs — инфраструктурные графы для TwinCap.
//   infra_graph build EDGES OUT       — типизированные рёбра -> простой граф, наибольшая компонента связности,
//                                       OUT.graph (формат METIS) и OUT.types (тип каждой вершины);
//   infra_graph report GRAPH TYPES NAME — сжатие без порционирования и доля склеенных объектов по типам.
mod tc;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use tc::*;

fn build(inp: &str, out: &str) {
    let t0 = now();
    let txt = std::fs::read_to_string(inp).unwrap();
    let mut id: HashMap<(String, String), usize> = HashMap::new();
    let mut ty: Vec<String> = vec![];
    let mut es = vec![];
    for line in txt.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 4 { continue; }
        let mut get = |a: &str, b: &str| -> usize {
            let k = (a.to_string(), b.to_string());
            if let Some(&x) = id.get(&k) { return x; }
            id.insert(k, ty.len()); ty.push(a.to_string()); ty.len() - 1
        };
        let u = get(f[0], f[1]);
        let v = get(f[2], f[3]);
        if u != v { es.push((u, v)); }
    }
    let n = ty.len();
    let mut g = from_edges(n, &es, None);
    for w in g.ew.iter_mut() { *w = 1; } // простой граф
    // наибольшая компонента связности
    let mut comp = vec![NONE; n];
    let (mut nc, mut best, mut bsz) = (0, 0, 0);
    for s in 0..n {
        if comp[s] != NONE { continue; }
        let mut st = vec![s]; comp[s] = nc; let mut sz = 0;
        while let Some(x) = st.pop() {
            sz += 1;
            for e in g.nb(x) { let y = g.adj[e]; if comp[y] == NONE { comp[y] = nc; st.push(y); } }
        }
        if sz > bsz { bsz = sz; best = nc; }
        nc += 1;
    }
    let mut nid = vec![NONE; n]; let mut k = 0;
    for v in 0..n { if comp[v] == best { nid[v] = k; k += 1; } }
    let mut e2 = vec![];
    for v in 0..n { if nid[v] != NONE { for e in g.nb(v) { if v < g.adj[e] { e2.push((nid[v], nid[g.adj[e]])); } } } }
    let h = from_edges(k, &e2, None);
    write_metis(&h, &format!("{}.graph", out));
    let mut ft = std::io::BufWriter::new(std::fs::File::create(format!("{}.types", out)).unwrap());
    let mut cnt: BTreeMap<String, usize> = BTreeMap::new();
    for v in 0..n { if nid[v] != NONE { writeln!(ft, "{}", ty[v]).unwrap(); *cnt.entry(ty[v].clone()).or_default() += 1; } }
    eprint!("{}: n={} m={} (компонент {}, из {} вершин)", out, h.n, h.m(), nc, n);
    for (t, c) in &cnt { eprint!(" {}={}", t, c); }
    eprintln!("  {:.2} c", sec(t0));
}

fn report(gp: &str, tp: &str, name: &str) {
    let g = read_metis(gp);
    let ty: Vec<String> = std::fs::read_to_string(tp).unwrap().lines().map(|s| s.to_string()).collect();
    let r = reduce(&g, &Opt::default()); // все правила, без порционирования
    let mut cs = vec![0usize; r.h.n];
    for v in 0..g.n { cs[r.map[v]] += 1; }
    let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for v in 0..g.n { let p = by.entry(&ty[v]).or_default(); p.0 += 1; if cs[r.map[v]] > 1 { p.1 += 1; } }
    print!("graph={},n={},m={},n_red={},m_red={},nred={:.4},mred={:.4},t={:.4}", name, g.n, g.m(), r.h.n, r.h.m(),
        r.h.n as f64 / g.n as f64, r.h.m() as f64 / g.m() as f64, r.t);
    for (t, p) in &by { print!(",type_{}={},merged_{}={:.4}", t, p.0, t, p.1 as f64 / p.0 as f64); }
    println!();
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("build") if a.len() >= 4 => build(&a[2], &a[3]),
        Some("report") if a.len() >= 5 => report(&a[2], &a[3], &a[4]),
        _ => { eprintln!("usage: infra_graph build EDGES OUT | infra_graph report GRAPH TYPES NAME"); std::process::exit(2); }
    }
}
