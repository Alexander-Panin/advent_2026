use std::collections::{HashSet, HashMap};
use std::io::{self, BufRead};

#[derive(Debug, Clone, Copy)]
struct Point(i64, i64);

#[derive(Debug)]
enum Action {
    Delta(i64, i64),
    Between(Option<Point>, Option<Point>),
    Exact(Point),
}

#[derive(Default, Debug)]
struct Magic {
    loc: HashMap<String, Action>,
    blockers: HashMap<String, HashSet<String>>,
}

fn d(v: &[u8]) -> i64 {
    let mut c = 0; 
    let k = if v[0] == b'-' {-1} else {1};
    let f = if v[0] == b'-' || v[0] == b'+' {1} else {0}; 
    for &x in &v[f..] {
        c = c * 10 + (x - b'0') as i64;
    } 
    c * k
}
fn s(xs: &[u8]) -> String { String::from_utf8(xs.to_vec()).unwrap() }

fn ds(xs: &[u8]) -> (i64, i64) { 
    let v: Vec<_> = xs.split(|&c| c == b',').collect();
    (d(v[0]), d(v[1]))
}

impl Magic {
    fn fill_one(&mut self, xs: Vec<u8>) {
        let v: Vec<_> = xs.split(|&c| c == b' ').collect();
        match (v[1], v[2]) {
            ([b'i', b's'], [b'a', b't']) => {
                let ds = ds(v[3]);
                self.loc.insert(s(v[0]), Action::Exact(Point(ds.0, ds.1)));
            }
            ([b'i', b's'], [b'b', b'e', b't', b'w', b'e', b'e', b'n']) => {
                self.loc.insert(s(v[0]), Action::Between(None, None));
                self.blockers.entry(s(v[3]))
                    .and_modify(|e| {e.insert(s(v[0]));})
                    .or_insert(HashSet::from([s(v[0])])); 
                self.blockers.entry(s(v[5]))
                    .and_modify(|e| {e.insert(s(v[0]));})
                    .or_insert(HashSet::from([s(v[0])])); 
            }
            ([b'i', b's'], _) => {
                let ds = ds(v[2]);
                self.loc.insert(s(v[0]), Action::Delta(ds.0, ds.1));
                // self.loc.insert(s(v[4]), Action::Delta(-1*ds.0, -1*ds.1));
                self.blockers.entry(s(v[4]))
                    .and_modify(|e| {e.insert(s(v[0]));})
                    .or_insert(HashSet::from([s(v[0])])); 
                // self.blockers.entry(s(v[0]))
                //     .and_modify(|e| {e.insert(s(v[4]));})
                //     .or_insert(HashSet::from([s(v[4])])); 
            }
            _ => unreachable!(),
        } 
    }

    fn fill(mut self, xss: Vec<Vec<u8>>) -> Self {
        for xs in xss { self.fill_one(xs); }
        self
    } 

    fn apply(&mut self) {

        let mut visited: HashSet<String> = HashSet::new();
        let mut q: Vec<(String, Point)> = vec![];
        for (k,v) in &self.loc {
            match v {
                Action::Exact(p) => {
                    q.push((k.clone(),*p));
                    visited.insert(k.into());
                }
                _ => {},
            }
        }
        let tmp = HashSet::new();

        while !q.is_empty() {
            let mut nq = vec![];
            for (kx, p) in q {
                for ky in self.blockers.get(&kx).unwrap_or(&tmp) {
                    // if visited.contains(ky) { continue; }
                    let z = self.loc.get_mut(ky).unwrap();
                    match z {
                        Action::Delta(dx,dy) => {
                            let new_point = Point(*dx+p.0, *dy+p.1);
                            *z = Action::Exact(new_point);
                            nq.push((ky.into(), new_point));
                            visited.insert(ky.into());
                        }
                        Action::Between(Some(a), None) => {
                            let new_point = Point((a.0+p.0)/2, (a.1+p.1)/2);
                            *z = Action::Exact(new_point);
                            nq.push((ky.into(), new_point));
                            visited.insert(ky.into());
                        }          
                        Action::Between(None, None) => {
                            *z = Action::Between(Some(p), None);
                        }
                        _ => {},
                    } 
                }
            }
            q = nq;  
        }
        // dbg!(&self);
        println!("X {:?}", self.loc.get("X"));
        println!("S {:?}", self.loc.get("S"));
        println!("NCPMSK {:?}", self.loc.get("NCPMSK"));
        println!("PJ {:?}", self.loc.get("PJ"));
        println!("WGG {:?}", self.loc.get("WGG"));
        println!("{:?}", self.loc.get("SHOVEL"));

    }
}

fn main() {
    let xs: Vec<Vec<u8>> = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.map(|s| s.trim().into()).ok())
        .collect();
    Magic::default().fill(xs).apply();
}








