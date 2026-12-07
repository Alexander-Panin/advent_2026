use std::collections::VecDeque;
use std::io::{self, BufRead};

struct Magic {
    graph: Vec<Vec<bool>>,
}

const N: usize = 2500;
// const N: usize = 10;

impl Default for Magic {
    fn default() -> Self {
        Self {
            graph: vec![vec![false; N]; N],
        }
    }
}

fn p(v: &[u8]) -> usize {
    let mut c = 0;
    for x in v {
        c = c * 10 + (x - b'0') as usize;
    }
    c
}

impl Magic {
    fn fill_one(&mut self, s: &[u8]) {
        let v: Vec<_> = s.split(|&x| b'-' == x).collect();
        let x: usize = p(v[0]);
        for y in v[1].split(|&x| b',' == x).map(p) {
            self.graph[x][y] = true;
            self.graph[y][x] = true;
        }
    }

    fn fill(mut self, xss: Vec<Vec<u8>>) -> Self {
        for xs in xss {
            self.fill_one(&xs);
        }
        self
    }

    fn alg(&self, value: usize) -> usize {
        let mut q = VecDeque::new();
        q.push_front((value, 0));
        let mut visited = vec![false; N];
        let mut distance = 0;
        visited[value] = true;
        while let Some((x, r)) = q.pop_front() {
            distance = r;
            for (_, i) in self.graph[x].iter().zip(0..).filter(|(y, _)| **y) {
                if !visited[i] {
                    q.push_back((i, r + 1));
                    visited[i] = true;
                }
            }
        }
        distance
    }

    fn apply(&self) {
        let mut r = vec![];
        for i in 0..N {
            let d = self.alg(i);
            r.push((d, i));
        }

        // dbg!(self.alg(1, 2));
        // dbg!(self.alg(2, 3));
        // dbg!(self.alg(7, 2026));

        r.sort_by_key(|t| t.0);
        r = r.into_iter().skip_while(|t| t.0 == 0).collect();
        println!("{:?}", r);
        println!("{:?}", r.len());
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
