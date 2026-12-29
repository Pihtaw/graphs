// bench.rs — сравнение «без сжатия / со сжатием» для METIS и KaHIP.
//   база:    G --разбиватель--> P
//   TwinCap: G --сжатие--> H --разбиватель--> P_H --проекция--> P
// Для каждой тройки (k, разбиватель, seed) печатается строка CSV. В каждом запуске
// проверяется, что разрез и веса частей после проекции совпадают с вычисленными на H.
// Запуск: bench GRAPH --name NAME --k 2,8 --part metis,kesoc,keco --seeds 3 --eps 0.03 --sigma 0.25
//         bench --header 1   (только заголовок CSV)
mod tc;
use std::collections::HashMap;
use tc::*;

#[link(name = "metis")]
extern "C" {
    fn METIS_SetDefaultOptions(o: *mut i32) -> i32;
    fn METIS_PartGraphKway(n: *const i32, ncon: *const i32, xa: *const i32, adj: *const i32, vw: *const i32,
        vs: *const i32, ew: *const i32, np: *const i32, tp: *const f32, ub: *const f32, o: *const i32,
        obj: *mut i32, part: *mut i32) -> i32;
}
#[link(name = "kahip")]
extern "C" {
    fn kahip_sizeof_idx() -> i32;
    fn kaffpa(n: *const i32, vw: *const i32, xa: *const i32, ew: *const i32, adj: *const i32, np: *const i32,
        imb: *const f64, quiet: bool, seed: i32, mode: i32, cut: *mut i32, part: *mut i32);
}
const METIS_NOPTIONS: usize = 40;
const OPT_SEED: usize = 9;
const OPT_UFACTOR: usize = 17;

// Запуск разбивателя; возвращает (разбиение, время в секундах).
fn run(g: &G, k: usize, eps: f64, seed: i32, who: &str) -> (Vec<usize>, f64) {
    let n = g.n as i32;
    let xa: Vec<i32> = g.xa.iter().map(|&x| x as i32).collect();
    let adj: Vec<i32> = g.adj.iter().map(|&x| x as i32).collect();
    let ew: Vec<i32> = g.ew.iter().map(|&x| x as i32).collect();
    let vw: Vec<i32> = g.vw.iter().map(|&x| x as i32).collect();
    let mut part = vec![0i32; g.n];
    let np = k as i32;
    let t0 = now();
    unsafe {
        if who == "metis" {
            let mut o = [0i32; METIS_NOPTIONS];
            METIS_SetDefaultOptions(o.as_mut_ptr());
            o[OPT_SEED] = seed;
            o[OPT_UFACTOR] = (eps * 1000.0).round() as i32;
            let (ncon, mut obj) = (1i32, 0i32);
            let st = METIS_PartGraphKway(&n, &ncon, xa.as_ptr(), adj.as_ptr(), vw.as_ptr(), std::ptr::null(), ew.as_ptr(),
                &np, std::ptr::null(), std::ptr::null(), o.as_ptr(), &mut obj, part.as_mut_ptr());
            assert!(st == 1, "METIS вернул ошибку");
        } else {
            let mode = match who { "kfast" => 0, "keco" => 1, "kfsoc" => 3, "kesoc" => 4, _ => panic!("неизвестный разбиватель {}", who) };
            let mut c = 0i32;
            kaffpa(&n, vw.as_ptr(), xa.as_ptr(), ew.as_ptr(), adj.as_ptr(), &np, &eps, true, seed, mode, &mut c, part.as_mut_ptr());
        }
    }
    let t = sec(t0);
    (part.iter().map(|&x| x as usize).collect(), t)
}

fn main() {
    let mut a: HashMap<String, String> = [("k", "2,8,32,128"), ("part", "metis,kesoc,keco"), ("seeds", "3"), ("eps", "0.03"),
        ("sigma", "0.25"), ("capmax", "16"), ("name", ""), ("header", "0")].iter().map(|(x, y)| (x.to_string(), y.to_string())).collect();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut path = String::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(key) = args[i].strip_prefix("--") { a.insert(key.to_string(), args[i + 1].clone()); i += 2; } else { path = args[i].clone(); i += 1; }
    }
    if a["header"] == "1" {
        println!("graph,k,partitioner,seed,n,m,n_red,m_red,t_reduce,base_t,base_cut,base_imb,red_t,red_t_proj,red_cut,red_imb,check");
        if path.is_empty() { return; }
    }
    unsafe { assert!(kahip_sizeof_idx() == 4, "KaHIP собран в 64-битном режиме"); }
    let g = read_metis(&path);
    let name = if a["name"].is_empty() { path.clone() } else { a["name"].clone() };
    let eps: f64 = a["eps"].parse().unwrap();
    let sigma: f64 = a["sigma"].parse().unwrap();
    let seeds: i32 = a["seeds"].parse().unwrap();
    let w = g.tw();
    for ks in a["k"].split(',') {
        let k: usize = ks.parse().unwrap();
        // вес порции s = sigma * eps * W / k
        let chunk = std::cmp::max(1, (sigma * eps * w as f64 / k as f64).floor() as i64);
        let o = Opt { cap_max: a["capmax"].parse().unwrap(), chunk, ..Opt::default() };
        let rd = reduce(&g, &o);
        for who in a["part"].split(',') {
            for s in 1..=seeds {
                let (pb, tb) = run(&g, k, eps, s, who);
                let (bc, bi) = (cut(&g, &pb), imbalance(&g, &pb, k));
                let (ph, th) = run(&rd.h, k, eps, s, who);
                let t1 = now();
                let pg = project(&ph, &rd.map);
                let tp = sec(t1);
                let (hc, rc) = (cut(&rd.h, &ph), cut(&g, &pg));
                let ok = hc == rc && block_w(&rd.h, &ph, k) == block_w(&g, &pg, k);
                println!("{},{},{},{},{},{},{},{},{:.6},{:.6},{},{:.5},{:.6},{:.6},{},{:.5},{}",
                    name, k, who, s, g.n, g.m(), rd.h.n, rd.h.m(), rd.t, tb, bc, bi, th, tp, rc, imbalance(&g, &pg, k), ok as u8);
            }
        }
    }
}
