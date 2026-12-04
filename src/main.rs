use std::io::{self, BufRead};

#[derive(Default)]
struct Magic {
    map: Matrix,
}

impl Magic {
    fn new(map: Matrix) -> Self {
        Self { map }
    }
}

type Matrix = Vec<Vec<u8>>;

impl Magic {
    fn apply(&mut self) {
        println!("hel")
    }
}

fn main() {
    let xs: Matrix = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.map(|s| s.trim().into()).ok())
        .collect();
    Magic::new(xs).apply();
}
