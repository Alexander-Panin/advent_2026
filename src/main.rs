use std::io::{self, BufRead};

struct Magic {
    display: Vec<bool>,
}

#[derive(Debug, Clone, Copy)]
enum Token {
    Button(u8),
    Mult(u8),
    Div(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

impl Default for Magic {
    fn default() -> Self {
        Self {
            display: vec![false; 10_000],
        }
    }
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

    fn step(&self, ch: Token, r: usize) -> usize {
        match ch {
            Token::Button(x) => {
                let tmp = r * 10 + (x as usize);
                if tmp > 9999 { r } else { tmp }
            }
            Token::Mult(x) => {
                let tmp = r * (x as usize);
                if tmp > 9999 { r } else { tmp }
            }
            Token::Div(x) => r / (x as usize),
            Token::Replace(x, y) => format!("{}", r)
                .replace(x, y.encode_utf8(&mut [0; 4]))
                .parse::<usize>()
                .unwrap(),
            Token::Oct => {
                let tmp = format!("{:o}", r).parse().unwrap();
                if tmp > 9999 { r } else { tmp }
            }
            Token::Bksp => r / 10,
        }
    }

    fn alg(&mut self, tokens: &[Token], acc: usize) {
        for t in tokens {
            let x = self.step(*t, acc);
            if !self.display[x] {
                self.display[x] = true;
                self.alg(tokens, x);
            }
        }
    }

    fn apply(&mut self, xs: Vec<u8>) {
        let tokens: Vec<_> = xs
            .split(|&x| x == b' ')
            .map(|t| self.token(&t[1..(t.len() - 1)]))
            .collect();
        self.alg(&tokens[..], 0);
        dbg!(&self.display);
        dbg!(
            self.display
                .iter()
                .zip(0..)
                .filter(|(x, _)| **x)
                .map(|(_, i)| i)
                .sum::<usize>()
        );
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
