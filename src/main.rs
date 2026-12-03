use std::io::{self, BufRead};

#[derive(Default)]
struct Magic {
    map: Matrix,
    dp: Vec<Vec<usize>>  
}

impl Magic {
    fn new(map: Matrix) -> Self {
        let (n,m) = (map.len(), map[0].len());
        Self { map, dp: vec![ vec![0; m] ;n] }
    }
}

type Matrix = Vec<Vec<u8>>;

impl Magic {

    fn is_cube(&self, i: usize, j: usize, ii: usize, jj: usize) -> bool {
        self.map[i][j] == b'#' &&
        self.map[ii][j] == b'#' &&
        self.map[i][jj] == b'#'
    }

    fn step(&self, mut i: usize, mut j: usize) -> usize {
        let (ii,jj) = (i,j);
        let mut c = 0;
        while i != 0 && j != 0 {
            i -= 1; j -= 1;
            c += if self.is_cube(i,j,ii,jj) {1} else {0};
        }
        return c;     
    }

    fn apply(&mut self) {
        let (n,m) = (self.map.len(), self.map[0].len());
        for i in 1..n {
            for j in 1..m {
                let c = if self.map[i][j] == b'#' {self.step(i, j)} else {0};
                self.dp[i][j] = self.dp[i-1][j] + self.dp[i][j-1] + c - self.dp[i-1][j-1];
            }
        }

        // for row in &self.dp {
        //     for value in row {
        //         print!("{value:>4}");
        //     }
        //     println!();
        // }
        // println!("{:#?}", self.dp);
        println!("{:?}", self.dp[n-1][m-1]);
    }
}

fn main() {
    let xs: Matrix = io::stdin().lock().lines()
        .filter_map(|line| Some(line.unwrap().trim().into()))
        .collect();
    Magic::new(xs).apply();
}