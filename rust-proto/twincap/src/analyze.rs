// analyze.rs — сводка результатов bench для отчёта.
// Конфигурация = (граф, k, разбиватель); по seed'ам берутся средние времени и разреза.
//   ускорение S = T_баз / (T_сж + T_разб(H) + T_пр),  отношение разрезов q = cut_TwinCap / cut_баз.
// Средние по конфигурациям — геометрические. Запуск: analyze results/infra_main.csv
use std::collections::BTreeMap;

fn gm(v: &[f64]) -> f64 { (v.iter().map(|x| x.ln()).sum::<f64>() / v.len() as f64).exp() }
fn med(v: &[f64]) -> f64 {
    let mut s = v.to_vec(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len(); if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}

struct C { tb: f64, tr: f64, cb: f64, cr: f64, ns: usize }

fn main() {
    let path = std::env::args().nth(1).unwrap_or("results/infra_main.csv".into());
    let txt = std::fs::read_to_string(&path).unwrap();
    let mut lines = txt.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|&h| h == name).unwrap();
    let (cg, ck, cp) = (col("graph"), col("k"), col("partitioner"));
    let (ctr, cbt, cbc, crt, ctp, crc, cri, cch) = (col("t_reduce"), col("base_t"), col("base_cut"), col("red_t"), col("red_t_proj"), col("red_cut"), col("red_imb"), col("check"));
    let mut cf: BTreeMap<(String, usize, String), C> = BTreeMap::new();
    let (mut runs, mut ok, mut maximb, mut maxat) = (0, 0, 0f64, String::new());
    for l in lines {
        let f: Vec<&str> = l.split(',').collect();
        if f.len() != head.len() { continue; }
        let x = |i: usize| f[i].parse::<f64>().unwrap();
        runs += 1; if f[cch] == "1" { ok += 1; }
        if x(cri) > maximb { maximb = x(cri); maxat = format!("{} k={} {}", f[cg], f[ck], f[cp]); }
        let c = cf.entry((f[cg].to_string(), f[ck].parse().unwrap(), f[cp].to_string())).or_insert(C { tb: 0., tr: 0., cb: 0., cr: 0., ns: 0 });
        c.tb += x(cbt); c.tr += x(ctr) + x(crt) + x(ctp); c.cb += x(cbc); c.cr += x(crc); c.ns += 1;
    }
    let parts = ["metis", "kesoc", "keco"];
    let sq = |c: &C| (c.tb / c.tr, c.cr / c.cb);
    println!("запусков {}, проверка проекции выполнена в {}, конфигураций {}", runs, ok, cf.len());
    println!("наибольший дисбаланс со сжатием {:.5} ({})", maximb, maxat);
    println!("\n== по графам (геом. среднее по k): S и q");
    let mut graphs: Vec<String> = cf.keys().map(|k| k.0.clone()).collect(); graphs.dedup();
    for g in &graphs {
        let ks: Vec<usize> = { let mut v: Vec<usize> = cf.keys().filter(|k| &k.0 == g).map(|k| k.1).collect(); v.dedup(); v };
        print!("{:<14} k={:<14}", g, format!("{:?}", ks));
        for p in parts {
            let v: Vec<(f64, f64)> = cf.iter().filter(|(k, _)| &k.0 == g && k.2 == p).map(|(_, c)| sq(c)).collect();
            if v.is_empty() { print!("  {:>6} {:>6}", "-", "-"); continue; }
            print!("  {:>6.2} {:>6.3}", gm(&v.iter().map(|x| x.0).collect::<Vec<_>>()), gm(&v.iter().map(|x| x.1).collect::<Vec<_>>()));
        }
        println!();
    }
    println!("\n== по разбивателям (все конфигурации)");
    for p in parts {
        let v: Vec<(f64, f64, bool)> = cf.iter().filter(|(k, _)| k.2 == p).map(|(k, c)| { let (s, q) = sq(c); (s, q, k.0 == "threat-intel") }).collect();
        let s: Vec<f64> = v.iter().map(|x| x.0).collect();
        let q: Vec<f64> = v.iter().map(|x| x.1).collect();
        let s_no: Vec<f64> = v.iter().filter(|x| !x.2).map(|x| x.0).collect();
        println!("{:<6} конфиг. {:>2}: S={:.2} (медиана {:.2}, без threat-intel {:.2}), q={:.3}, не хуже базы {}/{}",
            p, v.len(), gm(&s), med(&s), gm(&s_no), gm(&q), q.iter().filter(|&&x| x <= 1.0).count(), v.len());
    }
    println!("\n== по k (геом. среднее по графам): число конфигураций, S, q");
    for k in [2usize, 8, 32, 128] {
        print!("k={:<4}", k);
        for p in parts {
            let v: Vec<(f64, f64)> = cf.iter().filter(|(kk, _)| kk.1 == k && kk.2 == p).map(|(_, c)| sq(c)).collect();
            if v.is_empty() { continue; }
            print!("  {}: {} {:.2} {:.3}", p, v.len(), gm(&v.iter().map(|x| x.0).collect::<Vec<_>>()), gm(&v.iter().map(|x| x.1).collect::<Vec<_>>()));
        }
        println!();
    }
    println!("\n== threat-intel, отдельные конфигурации: T_баз, T_TwinCap (с), S, q");
    for ((g, k, p), c) in &cf {
        if g == "threat-intel" { let (s, q) = sq(c); println!("k={} {:<6} {:>9.2} {:>8.2} {:>7.2} {:.3}", k, p, c.tb / c.ns as f64, c.tr / c.ns as f64, s, q); }
    }
}
