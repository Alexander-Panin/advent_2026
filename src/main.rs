use itertools::iproduct;
use std::io::{self, BufRead};

#[derive(Default)]
struct Magic {}

#[derive(Debug, Clone, Copy)]
enum Token {
    Button(u8),
    Mult(u8),
    Div(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

impl Magic {
    fn token(&self, t: &[u8]) -> Token {
        match t {
            [b'o', b'c', b't'] => Token::Oct,
            [b'b', b'k', b's', b'p'] => Token::Bksp,
            x if x.len() == 1 => Token::Button(x[0] - b'0'),
            x if x.len() == 2 && x[0] == b'*' => Token::Mult(x[1] - b'0'),
            x if x.len() == 2 && x[0] == b'/' => Token::Div(x[1] - b'0'),
            x if x.len() == 4 => Token::Replace(x[0] as char, x[3] as char),
            _ => unreachable!(),
        }
    }

    fn alg(&self, xs: &[Token]) -> usize {
        use Token::*;
        let mut r: usize = 0;
        for ch in xs {
            match *ch {
                Button(x) => {
                    let tmp = r * 10 + (x as usize);
                    r = if tmp > 9999 {r} else {tmp};
                }
                Mult(x) => {
                    let tmp = r * (x as usize);
                    r = if tmp > 9999 {r} else {tmp};
                }
                Div(x) => {
                    r /= x as usize;
                }
                Replace(x, y) => {
                    r = format!("{}", r)
                        .replace(x, y.encode_utf8(&mut [0; 4]))
                        .parse::<usize>()
                        .unwrap();
                }
                Oct => {
                    let tmp = format!("{:o}", r).parse().unwrap();
                    r = if tmp > 9999 {r} else {tmp};
                }
                Bksp => {
                    r /= 10;
                }
            }
        }
        r
    }

    fn apply(&self, xs: Vec<u8>) {
        let tokens: Vec<_> = xs
            .split(|&x| x == b' ')
            .map(|t| self.token(&t[1..(t.len() - 1)]))
            .collect();
        let mut result: Vec<usize> = vec![];
        for (a,b,c,d, e,f,g,h, j,i,k) in iproduct!(
            tokens.clone(), 
            tokens.clone(), 
            tokens.clone(),
            tokens.clone(),

            tokens.clone(),
            tokens.clone(),
            tokens.clone(),
            tokens.clone(),

            tokens.clone(),
            tokens.clone(),
            tokens.clone(),
        ) {
            result.push(self.alg(&[a,b,c,d, f,e,g,h, j,i,k]));
        }
        result.sort();
        result.dedup();
        // dbg!(&result);
        dbg!(result.into_iter().sum::<usize>());
    }
}

fn main() {
    let mut xs: Vec<Vec<u8>> = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.map(|s| s.trim().into()).ok())
        .collect();
    Magic::default().apply(std::mem::take(&mut xs[0]));
}
