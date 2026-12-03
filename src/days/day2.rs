use std::io::{self, BufRead};
use std::mem::take;

#[derive(Default)]
struct Magic {
    pos: usize,
}

impl Magic {
    fn step(&mut self, k: usize) {
        let d = (k - self.pos % 6) % 6;
        self.pos += if d == 0 {6} else {d};
    }

    fn apply(&mut self, s: String) {
        let mut bytes = s.into_bytes();
        bytes.sort_by(|a,b| {
            let x = "rvbgyo".find(*a as char);
            let y = "rvbgyo".find(*b as char);
            x.cmp(&y)
        });
        for x in bytes {
            match x {
                b'r' => self.step(6),
                b'o' => self.step(7),
                b'y' => self.step(8),
                b'g' => self.step(9),
                b'b' => self.step(10),
                b'v' => self.step(11),
                _ => unreachable!(),
            }
        }
        println!("{}", self.pos);
    }
}

fn main() {
    let mut xs: Vec<String> = io::stdin().lock().lines()
        .filter_map(|line| Some(line.unwrap().trim().into()))
        .collect();
    Magic::default().apply(take(&mut xs[0]));
}