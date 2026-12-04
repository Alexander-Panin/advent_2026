use std::io::{self, BufRead};

#[derive(Default)]
struct Magic {
    map: Matrix,
    dp: Vec<Vec<usize>>,
}

impl Magic {
    fn new(map: Matrix) -> Self {
        let (n, m) = (map.len(), map[0].len());
        Self {
            map,
            dp: vec![vec![0; m]; n],
        }
    }
}

type Matrix = Vec<Vec<u8>>;
type Point = (i32, i32);

impl Magic {
    fn is_cube(&self, lb: Point, lt: Point, rt: Point) -> bool {
        self.map[lb.0 as usize][lb.1 as usize] == b'#'
            && self.map[lt.0 as usize][lt.1 as usize] == b'#'
            && self.map[rt.0 as usize][rt.1 as usize] == b'#'
    }

    fn guard(&self, p: Point, m: i32) -> bool {
        p.0 >= 0 && p.1 < m && p.1 >= 0
    }

    fn calc(
        &self,
        mut f: i32,
        l: i32,
        i: i32,
        j: i32,
        ii: i32,
        jj: i32,
    ) -> usize {
        let m = self.map[0].len() as i32;
        let mut c = 0;
        let (mut lb, mut lt, mut rt) = ((ii, j), (i, j), (i, jj));
        while f < l {
            if self.guard(lb, m) && self.guard(lt, m) && self.guard(rt, m) {
                c += if self.is_cube(lb, lt, rt) { 1 } else { 0 };
            }
            lb.0 -= 1;
            lb.1 += 1;
            lt.1 += 2;
            rt.0 += 1;
            rt.1 += 1;
            f += 1;
        }
        c
    }

    fn step(&self, mut i: i32, mut j: i32) -> usize {
        let (ii, jj) = (i, j);
        let mut c = 0;
        while i != 0 {
            i -= 1;
            j -= 1;
            c += self.calc(i, ii, i, j, ii, jj);
        }
        c
    }

    fn apply(&mut self) {
        let (n, m) = (self.map.len(), self.map[0].len());
        for i in 1..n {
            for j in 1..m {
                let c = if self.map[i][j] == b'#' {
                    self.step(i as i32, j as i32)
                } else {
                    0
                };
                self.dp[i][j] = self.dp[i - 1][j] + self.dp[i][j - 1] + c - self.dp[i - 1][j - 1];
            }
        }
        println!("{:?}", self.dp[n - 1][m - 1]);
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
