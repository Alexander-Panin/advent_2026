use std::io::{self, BufRead};
use std::collections::HashMap;

#[derive(Default)]
struct Magic {}

impl Magic {
    fn apply(&self, xs: Vec<i32>) {
        let mut map = HashMap::new();
        for x in xs {
            map.entry(x).and_modify(|e| *e += 1).or_insert(1);
        }
        let mut ys: Vec<_> = map.drain().collect();
        ys.sort_by_key(|t| t.1);
        // ys.reverse();
        let r = ys[0].0 * ys[1].0 * ys[2].0;
        println!("{}", r);
    }
}

fn main() {
    let xs: Vec<_> = io::stdin().lock().lines()
        .filter_map(|line| line.unwrap().trim().parse::<i32>().ok())
        .collect();
    Magic::default().apply(xs);
}