use std::io::{self, BufRead};

#[derive(Default)]
struct Magic {}

impl Magic {
    fn pat(&self, xs: &[u8], k: usize) -> Option<Vec<u8>> {
        let mut result = vec![b'?'; k];
        for ys in xs.chunks(k) {
            for i in 0..ys.len() {
                match (result[i], ys[i]) {
                    (b'?', b'?') => {}
                    (_, b'?') => {}
                    (b'?', y) => {
                        result[i] = y;
                    }
                    (x, y) if x != y => {
                        return None;
                    }
                    _ => {}
                }
            }
        }
        Some(result)
    }

    fn alg(&self, xs: Vec<u8>) -> usize {
        let mut r = xs.len();
        for i in 1..xs.len() {
            if let Some(_) = self.pat(&xs, i) {
                r = std::cmp::min(i, r);
            }
        }
        r
    }

    fn apply(&self, xss: Vec<Vec<u8>>) {
        let mut r = vec![];
        dbg!(xss[0].len());
        for xs in xss {
            r.push(self.alg(xs));
        }
        dbg!(r.into_iter().sum::<usize>());
    }
}

fn main() {
    let xs: Vec<Vec<u8>> = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.map(|s| s.trim().into()).ok())
        .collect();
    Magic::default().apply(vec![xs.into_iter().flatten().collect()]);
}
