// tc.rs — общий модуль TwinCap: граф в CSR, ввод-вывод METIS, сжатие, проекция, метрики.
// Подключается в каждую программу строкой `mod tc;` (без внешних крейтов, только std).
#![allow(dead_code)]
use std::collections::HashMap;
use std::io::{BufWriter, Write};
use std::time::Instant;

// ---------------------------------------------------------------- граф
// Неориентированный граф: соседи v лежат в adj[xa[v]..xa[v+1]] по возрастанию,
// ew — веса рёбер (параллельно adj), vw — веса вершин.
#[derive(Clone)]
pub struct G { pub n: usize, pub xa: Vec<usize>, pub adj: Vec<usize>, pub ew: Vec<i64>, pub vw: Vec<i64> }

impl G {
    pub fn m(&self) -> usize { self.adj.len() / 2 }
    pub fn deg(&self, v: usize) -> usize { self.xa[v + 1] - self.xa[v] }
    pub fn nb(&self, v: usize) -> std::ops::Range<usize> { self.xa[v]..self.xa[v + 1] }
    pub fn tw(&self) -> i64 { self.vw.iter().sum() }
}

// Граф по списку рёбер: петли выбрасываются, кратные рёбра складываются.
pub fn from_edges(n: usize, es: &[(usize, usize)], vw: Option<Vec<i64>>) -> G {
    let mut l: Vec<Vec<(usize, i64)>> = vec![vec![]; n];
    for &(u, v) in es { if u != v { l[u].push((v, 1)); l[v].push((u, 1)); } }
    let mut g = G { n, xa: vec![0; n + 1], adj: vec![], ew: vec![], vw: vw.unwrap_or(vec![1; n]) };
    for v in 0..n {
        l[v].sort();
        let mut last = usize::MAX;
        for &(u, w) in &l[v] {
            if u == last { *g.ew.last_mut().unwrap() += w; } else { g.adj.push(u); g.ew.push(w); last = u; }
        }
        g.xa[v + 1] = g.adj.len();
    }
    g
}

// Быстрый разбор целых из байтов (как в олимпиадах).
pub struct Sc<'a> { b: &'a [u8], p: usize }
impl<'a> Sc<'a> {
    pub fn new(b: &'a [u8]) -> Self { Sc { b, p: 0 } }
    // следующее число в текущей строке; None — строка кончилась (позиция встаёт на '\n')
    pub fn int_in_line(&mut self) -> Option<i64> {
        while self.p < self.b.len() && (self.b[self.p] == b' ' || self.b[self.p] == b'\t' || self.b[self.p] == b'\r') { self.p += 1; }
        if self.p >= self.b.len() || self.b[self.p] == b'\n' { return None; }
        let mut x = 0i64;
        while self.p < self.b.len() && self.b[self.p].is_ascii_digit() { x = x * 10 + (self.b[self.p] - b'0') as i64; self.p += 1; }
        Some(x)
    }
    pub fn next_line(&mut self) -> bool {
        while self.p < self.b.len() && self.b[self.p] != b'\n' { self.p += 1; }
        if self.p < self.b.len() { self.p += 1; true } else { false }
    }
    pub fn at_comment(&self) -> bool { self.p < self.b.len() && self.b[self.p] == b'%' }
}

// Чтение графа в формате METIS (fmt 0, 1, 10, 11).
pub fn read_metis(path: &str) -> G {
    let data = std::fs::read(path).unwrap_or_else(|_| panic!("нет файла {}", path));
    let mut s = Sc::new(&data);
    while s.at_comment() { s.next_line(); }
    let n = s.int_in_line().unwrap() as usize;
    let _m = s.int_in_line().unwrap();
    let fmt = s.int_in_line().unwrap_or(0);
    let (hv, he) = ((fmt / 10) % 10 == 1, fmt % 10 == 1);
    s.next_line();
    let mut g = G { n, xa: vec![0; n + 1], adj: vec![], ew: vec![], vw: vec![1; n] };
    for v in 0..n {
        while s.at_comment() { s.next_line(); }
        if hv { if let Some(w) = s.int_in_line() { g.vw[v] = w; } }
        let mut row: Vec<(usize, i64)> = vec![];
        while let Some(x) = s.int_in_line() {
            let w = if he { s.int_in_line().unwrap_or(1) } else { 1 };
            if x as usize - 1 != v { row.push((x as usize - 1, w)); }
        }
        s.next_line();
        row.sort();
        for (u, w) in row { g.adj.push(u); g.ew.push(w); }
        g.xa[v + 1] = g.adj.len();
    }
    g
}

pub fn write_metis(g: &G, path: &str) {
    let mut o = BufWriter::new(std::fs::File::create(path).unwrap());
    let wv = g.vw.iter().any(|&x| x != 1);
    let we = g.ew.iter().any(|&x| x != 1);
    write!(o, "{} {}", g.n, g.m()).unwrap();
    if wv || we { write!(o, " 0{}{}", wv as u8, we as u8).unwrap(); }
    writeln!(o).unwrap();
    for v in 0..g.n {
        if wv { write!(o, "{} ", g.vw[v]).unwrap(); }
        for e in g.nb(v) {
            write!(o, "{} ", g.adj[e] + 1).unwrap();
            if we { write!(o, "{} ", g.ew[e]).unwrap(); }
        }
        writeln!(o).unwrap();
    }
}

pub fn sm64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

// Детерминированный генератор псевдослучайных чисел (для verify и seed'ов).
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); sm64(self.0) }
    pub fn below(&mut self, k: u64) -> u64 { self.next() % k }
    pub fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}

pub fn now() -> Instant { Instant::now() }
pub fn sec(t: Instant) -> f64 { t.elapsed().as_secs_f64() }

// ---------------------------------------------------------------- метрики
pub fn cut(g: &G, p: &[usize]) -> i64 {
    let mut c = 0;
    for v in 0..g.n { for e in g.nb(v) { if p[v] != p[g.adj[e]] { c += g.ew[e]; } } }
    c / 2
}
pub fn block_w(g: &G, p: &[usize], k: usize) -> Vec<i64> {
    let mut w = vec![0; k];
    for v in 0..g.n { w[p[v]] += g.vw[v]; }
    w
}
pub fn imbalance(g: &G, p: &[usize], k: usize) -> f64 {
    let w = block_w(g, p, k);
    *w.iter().max().unwrap() as f64 / (g.tw() as f64 / k as f64) - 1.0
}
// L = (1 + eps) * ceil(W / k) — допустимый вес части
pub fn lmax(w: i64, k: usize, eps: f64) -> i64 { ((1.0 + eps) * ((w + k as i64 - 1) / k as i64) as f64).floor() as i64 }

// ---------------------------------------------------------------- сжатие TwinCap
// Правила: (R1) открытые близнецы N(u)=N(v); (R2) закрытые близнецы N[u]=N[v];
// (R3) одинаковые висячие деревья («шапочки») у одной вершины, изоморфизм — коды AHU.
// Классы отбираются попарно несмежными, режутся на порции веса <= chunk и стягиваются.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Cap, Open, Closed }

#[derive(Clone)]
pub struct Opt { pub caps: bool, pub open: bool, pub closed: bool, pub cap_max: usize, pub chunk: i64, pub nonadj: bool }
impl Default for Opt {
    fn default() -> Self { Opt { caps: true, open: true, closed: true, cap_max: 16, chunk: i64::MAX, nonadj: true } }
}

pub struct Red { pub h: G, pub map: Vec<usize>, pub t: f64, pub classes: usize, pub rejected: usize }

struct Cand { kind: Kind, mem: Vec<usize>, cw: i64, attach: usize }

// Стягивание по отображению map: v -> map[v] in 0..nr. O(n + m).
pub fn contract(g: &G, map: &[usize], nr: usize) -> G {
    let mut vw = vec![0i64; nr];
    let mut by: Vec<Vec<usize>> = vec![vec![]; nr];
    for v in 0..g.n { vw[map[v]] += g.vw[v]; by[map[v]].push(v); }
    let mut h = G { n: nr, xa: vec![0; nr + 1], adj: vec![], ew: vec![], vw };
    let mut mark = vec![usize::MAX; nr];
    let mut pos = vec![0usize; nr];
    let mut row: Vec<(usize, i64)> = vec![];
    for r in 0..nr {
        row.clear();
        for &u in &by[r] {
            for e in g.nb(u) {
                let x = map[g.adj[e]];
                if x == r { continue; }
                if mark[x] != r { mark[x] = r; pos[x] = row.len(); row.push((x, g.ew[e])); } else { row[pos[x]].1 += g.ew[e]; }
            }
        }
        row.sort();
        for &(x, w) in &row { h.adj.push(x); h.ew.push(w); }
        h.xa[r + 1] = h.adj.len();
    }
    h
}

// Висячий лес: снимаем вершины степени <= 1 (остаётся 2-ядро).
pub struct Forest { pub rem: Vec<bool>, pub par: Vec<usize>, pub order: Vec<usize>, pub size: Vec<usize>, pub code: Vec<usize> }
pub const NONE: usize = usize::MAX;

pub fn forest(g: &G) -> Forest {
    let n = g.n;
    let mut f = Forest { rem: vec![false; n], par: vec![NONE; n], order: vec![], size: vec![0; n], code: vec![NONE; n] };
    let mut deg: Vec<usize> = (0..n).map(|v| g.deg(v)).collect();
    let mut q: Vec<usize> = (0..n).filter(|&v| deg[v] <= 1).collect();
    let mut qi = 0;
    while qi < q.len() {
        let v = q[qi]; qi += 1;
        if f.rem[v] { continue; }
        f.rem[v] = true; f.order.push(v);
        let p = g.nb(v).map(|e| g.adj[e]).find(|&u| !f.rem[u]).unwrap_or(NONE);
        f.par[v] = p;
        if p != NONE { deg[p] -= 1; if deg[p] == 1 { q.push(p); } }
    }
    // код AHU: номер кортежа (вес вершины, вес ребра к родителю, отсортированные коды детей)
    let mut dict: HashMap<Vec<i64>, usize> = HashMap::new();
    for i in 0..f.order.len() {
        let v = f.order[i];
        let (mut key, mut sz, mut wp) = (vec![], 1, 0);
        for e in g.nb(v) {
            let u = g.adj[e];
            if u == f.par[v] { wp = g.ew[e]; } else if f.rem[u] && f.par[u] == v { key.push(f.code[u] as i64); sz += f.size[u]; }
        }
        key.sort();
        key.insert(0, wp); key.insert(0, g.vw[v]);
        let id = dict.len();
        f.code[v] = *dict.entry(key).or_insert(id);
        f.size[v] = sz;
    }
    f
}

pub fn subtree(g: &G, f: &Forest, root: usize, out: &mut Vec<usize>) {
    out.clear(); out.push(root);
    let mut i = 0;
    while i < out.len() {
        let v = out[i]; i += 1;
        for e in g.nb(v) { let u = g.adj[e]; if f.rem[u] && f.par[u] == v { out.push(u); } }
    }
}

// Классы открытых (closed = false) или закрытых близнецов среди вершин с ok[v].
// Хеш окрестности (не зависит от порядка) + точная проверка внутри групп. O(m log n).
pub fn twins(g: &G, ok: &[bool], closed: bool) -> Vec<Vec<usize>> {
    let mut h: Vec<(u64, usize)> = vec![];
    for v in 0..g.n {
        if !ok[v] { continue; }
        let mut s = sm64((g.vw[v] as u64).wrapping_mul(1315423911).wrapping_add(if closed { 7 } else { 3 }));
        for e in g.nb(v) { s = s.wrapping_add(sm64(((g.adj[e] as u64) << 20) ^ if closed { 0 } else { g.ew[e] as u64 })); }
        if closed { s = s.wrapping_add(sm64((v as u64) << 20)); }
        h.push((s, v));
    }
    h.sort();
    let same_open = |a: usize, b: usize| {
        g.deg(a) == g.deg(b) && g.vw[a] == g.vw[b]
            && (0..g.deg(a)).all(|i| g.adj[g.xa[a] + i] == g.adj[g.xa[b] + i] && g.ew[g.xa[a] + i] == g.ew[g.xa[b] + i])
    };
    let same_closed = |a: usize, b: usize| {
        if g.deg(a) != g.deg(b) || g.vw[a] != g.vw[b] { return false; }
        let (mut i, mut j, mut wa, mut wb) = (g.xa[a], g.xa[b], -1i64, -1i64);
        let (ea, eb) = (g.xa[a + 1], g.xa[b + 1]);
        while i < ea || j < eb {
            if i < ea && g.adj[i] == b { wa = g.ew[i]; i += 1; continue; }
            if j < eb && g.adj[j] == a { wb = g.ew[j]; j += 1; continue; }
            if i >= ea || j >= eb || g.adj[i] != g.adj[j] || g.ew[i] != g.ew[j] { return false; }
            i += 1; j += 1;
        }
        wa >= 0 && wa == wb
    };
    let mut res = vec![];
    let mut i = 0;
    while i < h.len() {
        let mut j = i;
        while j < h.len() && h[j].0 == h[i].0 { j += 1; }
        let mut rest: Vec<usize> = h[i..j].iter().map(|x| x.1).collect();
        while rest.len() >= 2 {
            let r0 = rest[0];
            let (cls, other): (Vec<usize>, Vec<usize>) =
                rest.iter().partition(|&&x| x == r0 || if closed { same_closed(r0, x) } else { same_open(r0, x) });
            if cls.len() >= 2 { res.push(cls); }
            rest = other;
        }
        i = j;
    }
    res
}

pub fn reduce(g: &G, o: &Opt) -> Red {
    let t0 = now();
    let mut cs: Vec<Cand> = vec![];
    let mut in_cap = vec![false; g.n];
    let mut tmp = vec![];
    let f = if o.caps { forest(g) } else { Forest { rem: vec![false; g.n], par: vec![NONE; g.n], order: vec![], size: vec![0; g.n], code: vec![NONE; g.n] } };
    // (R3) максимальные шапочки размера <= cap_max, сгруппированные по (точка прикрепления, код)
    if o.caps {
        let mut caps: Vec<(usize, usize, usize)> = vec![];
        for &v in &f.order {
            let p = f.par[v];
            if p == NONE || f.size[v] > o.cap_max { continue; }
            if f.rem[p] && f.size[p] <= o.cap_max { continue; } // не максимальная
            caps.push((p, f.code[v], v));
        }
        caps.sort();
        let mut i = 0;
        while i < caps.len() {
            let mut j = i;
            while j < caps.len() && caps[j].0 == caps[i].0 && caps[j].1 == caps[i].1 { j += 1; }
            if j - i >= 2 {
                subtree(g, &f, caps[i].2, &mut tmp);
                let cw = tmp.iter().map(|&x| g.vw[x]).sum();
                let mut c = Cand { kind: Kind::Cap, mem: vec![], cw, attach: caps[i].0 };
                for k in i..j {
                    c.mem.push(caps[k].2);
                    subtree(g, &f, caps[k].2, &mut tmp);
                    for &x in &tmp { in_cap[x] = true; }
                }
                cs.push(c);
            }
            i = j;
        }
    }
    // (R1), (R2) близнецы среди вершин вне шапочек
    let mut ok: Vec<bool> = in_cap.iter().map(|&x| !x).collect();
    if o.open {
        for cl in twins(g, &ok, false) {
            for &v in &cl { ok[v] = false; }
            cs.push(Cand { kind: Kind::Open, cw: g.vw[cl[0]], mem: cl, attach: NONE });
        }
    }
    if o.closed {
        for cl in twins(g, &ok, true) { cs.push(Cand { kind: Kind::Closed, cw: g.vw[cl[0]], mem: cl, attach: NONE }); }
    }
    // жадный отбор попарно несмежных классов (тяжёлые первыми) и порционирование
    cs.sort_by(|a, b| (b.cw * b.mem.len() as i64).cmp(&(a.cw * a.mem.len() as i64)));
    let mut owner = vec![NONE; g.n];
    let mut map = vec![NONE; g.n];
    let (mut id, mut acc, mut rej) = (0usize, 0usize, 0usize);
    for (ci, c) in cs.iter().enumerate() {
        if o.nonadj {
            let good = if c.kind == Kind::Cap { owner[c.attach] == NONE } else {
                let r = c.mem[0];
                g.nb(r).all(|e| owner[g.adj[e]] == NONE || owner[g.adj[e]] == ci)
            };
            if !good { rej += 1; continue; }
        }
        for &v in &c.mem { owner[v] = ci; }
        acc += 1;
        let t = c.mem.len();
        let per = std::cmp::max(1, o.chunk / std::cmp::max(1, c.cw)) as usize; // копий в порции
        let nch = t / per + if t % per != 0 { 1 } else { 0 };
        for k in 0..nch {
            let (lo, hi) = (t * k / nch, t * (k + 1) / nch);
            for q in lo..hi {
                if c.kind == Kind::Cap { subtree(g, &f, c.mem[q], &mut tmp); for &x in &tmp { map[x] = id; } } else { map[c.mem[q]] = id; }
            }
            id += 1;
        }
    }
    for v in 0..g.n { if map[v] == NONE { map[v] = id; id += 1; } }
    let h = contract(g, &map, id);
    Red { h, map, t: sec(t0), classes: acc, rejected: rej }
}

// Проекция: вершина получает часть своей порции.
pub fn project(ph: &[usize], map: &[usize]) -> Vec<usize> { map.iter().map(|&r| ph[r]).collect() }
