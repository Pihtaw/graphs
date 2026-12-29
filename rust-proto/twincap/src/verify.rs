// verify.rs — проверка реализации полным перебором на малых графах.
// Утверждения доказаны; перебор проверяет, что программа им соответствует и что в формулировках
// не пропущено условие (тогда нашёлся бы контрпример).
//   V1  лемма о проекции: разрез и веса частей после проекции совпадают с вычисленными на H;
//   V2  теорема об обмене: есть оптимум, где разорвано <= k-1 классов близнецов (единичные веса);
//   V3  без условия попарной несмежности классов V2 перестаёт выполняться (ищем контрпримеры);
//   V4  теорема о двусторонней оценке: OPT(G,L) <= OPT(H,L) и OPT(H,L+Delta) <= OPT(G,L);
//   V5  та же оценка для полного сжатия с висячими деревьями.
// Запуск: verify [число испытаний = 3000]
mod tc;
use std::collections::BTreeMap;
use tc::*;

// Полный перебор k-разбиений с весом частей <= L. Возвращает (оптимальный разрез,
// минимум числа разорванных классов среди оптимальных разбиений).
fn brute(g: &G, k: usize, l: i64, cls: &[Vec<usize>]) -> (i64, usize) {
    let n = g.n;
    let (mut best, mut ms) = (i64::MAX, usize::MAX);
    let total = k.pow(n as u32 - 1); // вершина 0 всегда в части 0
    let mut p = vec![0usize; n];
    for code in 0..total {
        let mut c = code;
        for i in 1..n { p[i] = c % k; c /= k; }
        let mut bw = vec![0i64; k];
        for v in 0..n { bw[p[v]] += g.vw[v]; }
        if bw.iter().any(|&w| w > l) { continue; }
        let ct = cut(g, &p);
        if ct > best { continue; }
        let sp = cls.iter().filter(|cl| cl.iter().any(|&x| p[x] != p[cl[0]])).count();
        if ct < best { best = ct; ms = sp; } else { ms = ms.min(sp); }
    }
    (best, ms)
}

// Случайный граф: ядро G(b, 1/2) + посаженные близнецы, листья, висячие пути, биклики.
fn inst(r: &mut Rng, nmax: usize, caps: bool) -> G {
    let b = 3 + r.below(4) as usize;
    let mut es: Vec<(usize, usize)> = vec![];
    for i in 0..b { for j in i + 1..b { if r.f() < 0.5 { es.push((i, j)); } } }
    let mut n = b;
    loop {
        let mut nb = vec![vec![]; n];
        for &(x, y) in &es { nb[x].push(y); nb[y].push(x); }
        let mut kind = r.below(if caps { 5 } else { 4 });
        if kind == 3 && !caps { kind = 4; }
        let v = r.below(n as u64) as usize;
        match kind {
            0 => { let c = 1 + r.below(3) as usize; if n + c > nmax { break; } // открытые близнецы
                   for _ in 0..c { for &x in &nb[v] { es.push((n, x)); } n += 1; } }
            1 => { if n + 1 > nmax { break; } // закрытый близнец
                   for &x in &nb[v] { es.push((n, x)); } es.push((n, v)); n += 1; }
            2 => { let c = 2 + r.below(4) as usize; if n + c > nmax { break; } // пучок листьев
                   for _ in 0..c { es.push((n, v)); n += 1; } }
            3 => { if n + 4 > nmax { break; } // два одинаковых висячих пути длины 2
                   for _ in 0..2 { es.push((v, n)); es.push((n, n + 1)); n += 2; } }
            _ => { let (a, bb) = (2 + r.below(2) as usize, 2 + r.below(2) as usize); if n + a + bb > nmax { break; } // биклика
                   for i in 0..a { es.push((n + i, v)); for j in 0..bb { es.push((n + i, n + a + j)); } } n += a + bb; }
        }
    }
    from_edges(n, &es, None)
}

fn classes(rd: &Red, n: usize) -> Vec<Vec<usize>> {
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for v in 0..n { by.entry(rd.map[v]).or_default().push(v); }
    by.into_values().filter(|l| l.len() >= 2).collect()
}

fn main() {
    let trials: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(3000);
    let mut r = Rng(20261229);
    let (mut v1, mut v1ok, mut v2, mut v2ok, mut v3, mut v3bad, mut v4, mut v4ok, mut v5, mut v5ok) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let mut hist = [[0usize; 4]; 4];
    for t in 0..trials {
        let k = if t % 3 == 2 { 3 } else { 2 };
        let nmax = if k == 2 { 15 } else { 10 };
        let eps = [0.0, 0.1, 0.3][t % 3];
        // только близнецы, единичные веса, без порций
        let g = inst(&mut r, nmax, false);
        let l = lmax(g.tw(), k, eps);
        let o = Opt { caps: false, ..Opt::default() };
        let rd = reduce(&g, &o);
        let cl = classes(&rd, g.n);
        // V1: случайные разбиения H переносятся на G без изменения разреза и весов частей
        for _ in 0..5 {
            let ph: Vec<usize> = (0..rd.h.n).map(|_| r.below(k as u64) as usize).collect();
            let pg = project(&ph, &rd.map);
            v1 += 1;
            if cut(&rd.h, &ph) == cut(&g, &pg) && block_w(&rd.h, &ph, k) == block_w(&g, &pg, k) { v1ok += 1; }
        }
        // V2: минимум разорванных классов среди оптимальных разбиений <= k-1
        let (og, ms) = brute(&g, k, l, &cl);
        if og == i64::MAX { continue; }
        v2 += 1; if ms <= k - 1 { v2ok += 1; }
        hist[k][ms.min(3)] += 1;
        // V4: двусторонняя оценка при весе порции s
        for s in [1i64, 2, 3, i64::MAX] {
            let rc = reduce(&g, &Opt { chunk: s, ..o.clone() });
            let delta = (k * (k - 1) / 2 * (k - 1)) as i64 * s.min(g.n as i64);
            let (oh, _) = brute(&rc.h, k, l, &[]);
            let (oh2, _) = brute(&rc.h, k, l + delta, &[]);
            v4 += 1; if oh >= og && oh2 <= og { v4ok += 1; }
        }
        // V3: без несмежности ищем оптимумы, где обязательно разорвано больше k-1 классов
        let ra = reduce(&g, &Opt { nonadj: false, ..o.clone() });
        let (_, msa) = brute(&g, k, l, &classes(&ra, g.n));
        v3 += 1; if msa > k - 1 { v3bad += 1; }
        // V5: полное сжатие с висячими деревьями
        let gc = inst(&mut r, nmax, true);
        let lc = lmax(gc.tw(), k, eps);
        let of = Opt { cap_max: 4, chunk: 3, ..Opt::default() };
        let rf = reduce(&gc, &of);
        let (ogc, _) = brute(&gc, k, lc, &[]);
        if ogc == i64::MAX { continue; }
        let delta = ogc * of.cap_max as i64 + (2 * k * (k - 1) / 2 * (k - 1)) as i64 * of.chunk;
        let (ohf, _) = brute(&rf.h, k, lc + delta, &[]);
        let (ohf0, _) = brute(&rf.h, k, lc, &[]);
        v5 += 1; if ohf <= ogc && ohf0 >= ogc { v5ok += 1; }
    }
    println!("V1 лемма о проекции: {}/{}", v1ok, v1);
    println!("V2 разорвано <= k-1 классов в некотором оптимуме: {}/{}", v2ok, v2);
    println!("V2 гистограмма минимума разорванных классов, k=2: 0:{} 1:{} 2:{} 3+:{}; k=3: 0:{} 1:{} 2:{} 3+:{}",
        hist[2][0], hist[2][1], hist[2][2], hist[2][3], hist[3][0], hist[3][1], hist[3][2], hist[3][3]);
    println!("V3 контрпримеры без условия несмежности: {}/{}", v3bad, v3);
    println!("V4 двусторонняя оценка: {}/{}", v4ok, v4);
    println!("V5 полное сжатие с висячими деревьями: {}/{}", v5ok, v5);
    // C4 = K_{2,2}: два смежных класса близнецов, оба обязаны разорваться
    let c4 = from_edges(4, &[(0, 1), (1, 2), (2, 3), (3, 0)], None);
    let (oc, mc) = brute(&c4, 2, 2, &[vec![0, 2], vec![1, 3]]);
    println!("Пример C4: OPT={}, минимум разорванных классов={}", oc, mc);
}
