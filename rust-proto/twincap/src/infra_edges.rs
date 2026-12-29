// infra_edges.rs — типизированные списки рёбер инфраструктурных графов из открытых источников.
//   ipverse/as-metadata (as.json)       — AS: организация, страна, провайдеры транзита;
//   sapics/ip-location-db (origin-asn)  — какие диапазоны IPv4 анонсирует каждая AS;
//   firehol/blocklist-ipsets (*.ipset)  — открытые фиды индикаторов угроз;
//   Packages-main, Packages-universe    — зависимости пакетов Ubuntu 24.04 (уже распакованные xz).
// Персональные данные не используются. Выход: DIR/edges/*.edges, строка "типA\tidA\tтипB\tidB".
// Запуск: infra_edges DIR
use std::collections::{HashMap, HashSet};
use std::io::{BufWriter, Write};

// ---------------------------------------------------------------- мини-разбор JSON
enum J { Null, B, N(f64), S(String), A(Vec<J>), O(Vec<(String, J)>) }
impl J {
    fn get(&self, k: &str) -> Option<&J> { if let J::O(v) = self { v.iter().find(|x| x.0 == k).map(|x| &x.1) } else { None } }
    fn num(&self) -> Option<i64> { if let J::N(x) = self { Some(*x as i64) } else { None } }
    fn st(&self) -> Option<&str> { if let J::S(s) = self { Some(s) } else { None } }
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && (self.b[self.i] as char).is_ascii_whitespace() { self.i += 1; } }
    fn val(&mut self) -> J {
        self.ws();
        match self.b[self.i] {
            b'{' => {
                self.i += 1; let mut v = vec![];
                loop {
                    self.ws();
                    if self.b[self.i] == b'}' { self.i += 1; break; }
                    if self.b[self.i] == b',' { self.i += 1; continue; }
                    let k = self.string(); self.ws(); self.i += 1; // ':'
                    v.push((k, self.val()));
                }
                J::O(v)
            }
            b'[' => {
                self.i += 1; let mut v = vec![];
                loop {
                    self.ws();
                    if self.b[self.i] == b']' { self.i += 1; break; }
                    if self.b[self.i] == b',' { self.i += 1; continue; }
                    v.push(self.val());
                }
                J::A(v)
            }
            b'"' => J::S(self.string()),
            b't' => { self.i += 4; J::B }
            b'f' => { self.i += 5; J::B }
            b'n' => { self.i += 4; J::Null }
            _ => {
                let s = self.i;
                while self.i < self.b.len() && b"+-0123456789.eE".contains(&self.b[self.i]) { self.i += 1; }
                J::N(std::str::from_utf8(&self.b[s..self.i]).unwrap().parse().unwrap())
            }
        }
    }
    fn string(&mut self) -> String {
        self.i += 1; let mut out: Vec<u8> = vec![];
        while self.b[self.i] != b'"' {
            if self.b[self.i] == b'\\' {
                self.i += 1;
                match self.b[self.i] {
                    b'u' => {
                        let h = u32::from_str_radix(std::str::from_utf8(&self.b[self.i + 1..self.i + 5]).unwrap(), 16).unwrap();
                        self.i += 4;
                        let c = char::from_u32(h).unwrap_or('?');
                        let mut buf = [0u8; 4]; out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                    }
                    b'n' => out.push(b'\n'), b't' => out.push(b'\t'), c => out.push(c),
                }
            } else { out.push(self.b[self.i]); }
            self.i += 1;
        }
        self.i += 1;
        String::from_utf8_lossy(&out).into_owned()
    }
}

fn ip4(s: &str) -> Option<u32> {
    let p: Vec<&str> = s.split('.').collect();
    if p.len() != 4 { return None; }
    let mut x = 0u32;
    for q in p { let v: u32 = q.parse().ok()?; if v > 255 { return None; } x = x * 256 + v; }
    Some(x)
}

// ключ организации: описание AS в нижнем регистре, всё кроме [a-z0-9а-я] — пробел
fn org_key(d: &str) -> Option<String> {
    let mut s = String::new();
    let mut sp = false;
    for c in d.trim().chars().flat_map(|c| c.to_lowercase()) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || ('а'..='я').contains(&c) { if sp && !s.is_empty() { s.push(' '); } sp = false; s.push(c); } else { sp = true; }
    }
    if s.is_empty() { None } else { Some(s) }
}

fn write(dir: &str, name: &str, es: &[(String, String, String, String)]) {
    let mut o = BufWriter::new(std::fs::File::create(format!("{}/edges/{}.edges", dir, name)).unwrap());
    for (a, x, b, y) in es { writeln!(o, "{}\t{}\t{}\t{}", a, x, b, y).unwrap(); }
    eprintln!("{}: {} рёбер", name, es.len());
}

fn main() {
    let d = std::env::args().nth(1).expect("usage: infra_edges DIR");
    std::fs::create_dir_all(format!("{}/edges", d)).unwrap();
    let e4 = |a: &str, x: String, b: &str, y: String| (a.to_string(), x, b.to_string(), y);

    // ---------------------------------------------------------------- AS
    let raw = std::fs::read(format!("{}/as.json", d)).unwrap();
    let js = P { b: &raw, i: 0 }.val();
    let mut cc: HashMap<i64, String> = HashMap::new();
    let mut org: HashMap<i64, String> = HashMap::new();
    let mut prov: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut asns: Vec<i64> = vec![];
    if let J::A(v) = &js {
        for a in v {
            let asn = a.get("asn").and_then(|x| x.num()).unwrap();
            asns.push(asn);
            if let Some(m) = a.get("metadata") {
                if let Some(c) = m.get("countryCode").and_then(|x| x.st()) { cc.insert(asn, c.to_string()); }
                if let Some(k) = m.get("description").and_then(|x| x.st()).and_then(org_key) { org.insert(asn, k); }
            }
            if let Some(J::A(ps)) = a.get("stats").and_then(|s| s.get("connectivity")).and_then(|c| c.get("providerAsns")) {
                let ps: Vec<i64> = ps.iter().filter_map(|x| x.num()).collect();
                if !ps.is_empty() { prov.insert(asn, ps); }
            }
        }
    }
    drop(js);
    // (1) транзит: AS — провайдер
    let mut tr = vec![];
    for &a in &asns { if let Some(ps) = prov.get(&a) { for &p in ps { tr.push(e4("AS", a.to_string(), "AS", p.to_string())); } } }
    write(&d, "as-transit", &tr);

    // ---------------------------------------------------------------- IP-диапазоны -> AS
    let mut rng: Vec<(u32, u32, i64)> = vec![];
    for line in std::fs::read_to_string(format!("{}/origin-asn-ipv4.csv", d)).unwrap().lines() {
        let f: Vec<&str> = line.splitn(4, ',').collect();
        if f.len() < 3 { continue; }
        if let (Some(s), Some(e), Ok(a)) = (ip4(f[0]), ip4(f[1]), f[2].parse::<i64>()) { rng.push((s, e, a)); }
    }
    let rng_sorted = { let mut r = rng.clone(); r.sort(); r };

    // (2) инвентаризация страны: организация — AS — IP-диапазон, плюс транзит
    for c in ["DE", "NL", "BR"] {
        let mine: HashSet<i64> = asns.iter().copied().filter(|a| cc.get(a).map(|x| x == c).unwrap_or(false)).collect();
        let mut es = vec![];
        for &a in &asns {
            if !mine.contains(&a) { continue; }
            if let Some(ps) = prov.get(&a) { for &p in ps { es.push(e4("AS", a.to_string(), "AS", p.to_string())); } }
            if let Some(o) = org.get(&a) { es.push(e4("ORG", o.clone(), "AS", a.to_string())); }
        }
        for &(s, e, a) in &rng { if mine.contains(&a) { es.push(e4("NET", format!("{}-{}", s, e), "AS", a.to_string())); } }
        write(&d, &format!("inventory-{}", c), &es);
    }

    // (3) индикаторы угроз: фид — IP — AS — провайдер AS
    let ip2as = |ip: u32| -> Option<i64> {
        let i = rng_sorted.partition_point(|x| x.0 <= ip);
        if i > 0 && ip <= rng_sorted[i - 1].1 { Some(rng_sorted[i - 1].2) } else { None }
    };
    let mut files: Vec<String> = std::fs::read_dir(format!("{}/firehol", d)).unwrap()
        .map(|x| x.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    let mut es = vec![];
    let mut seen: HashSet<i64> = HashSet::new();
    let mut seen_order: Vec<i64> = vec![];
    for f in &files {
        let feed = f.rsplitn(2, '.').last().unwrap().to_string();
        for line in std::fs::read_to_string(format!("{}/firehol/{}", d, f)).unwrap().lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') { continue; }
            if let Some(ip) = ip4(l) {
                es.push(e4("FEED", feed.clone(), "IP", ip.to_string()));
                if let Some(a) = ip2as(ip) {
                    es.push(e4("IP", ip.to_string(), "AS", a.to_string()));
                    if seen.insert(a) { seen_order.push(a); }
                }
            }
        }
    }
    for &a in &seen_order { if let Some(ps) = prov.get(&a) { for &p in ps { es.push(e4("AS", a.to_string(), "AS", p.to_string())); } } }
    write(&d, "threat-intel", &es);

    // (4) зависимости пакетов Ubuntu 24.04 (main + universe)
    let mut es = vec![];
    for comp in ["main", "universe"] {
        let txt = String::from_utf8_lossy(&std::fs::read(format!("{}/Packages-{}", d, comp)).unwrap()).into_owned();
        let mut pkg: Option<String> = None;
        for line in txt.lines() {
            if let Some(r) = line.strip_prefix("Package:") { pkg = r.split_whitespace().next().map(|s| s.to_string()); }
            else if line.starts_with("Depends:") || line.starts_with("Pre-Depends:") {
                if let Some(p) = &pkg {
                    for alt in line.splitn(2, ':').nth(1).unwrap().split(',') {
                        let first = alt.split('|').next().unwrap().trim();
                        if let Some(w) = first.split_whitespace().next() {
                            let dep = w.split(':').next().unwrap();
                            if !dep.is_empty() && dep != p { es.push(e4("PKG", p.clone(), "PKG", dep.to_string())); }
                        }
                    }
                }
            }
        }
    }
    write(&d, "ubuntu-deps", &es);
}
