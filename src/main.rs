use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::io::{self, BufRead};

type Map = Vec<Vec<u8>>;

#[derive(Default)]
struct Magic {
    map: Vec<Map>,
}

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
struct Point(usize, usize);

#[derive(Clone, Copy, Debug)]
struct Loc {
    name: u8,
    point: Point,
    distance: usize,
}

impl PartialOrd for Loc {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Loc {
    fn cmp(&self, other: &Self) -> Ordering {
        other.distance.cmp(&self.distance)
    }
}

impl Eq for Loc {}

impl PartialEq for Loc {
    fn eq(&self, other: &Self) -> bool {
        other.distance == self.distance
    }
}

impl Magic {
    fn one(&self, x: &Loc, i: i32, j: i32, map: &Map) -> Loc {
        let a = (x.point.0 as i32 + i) as usize;
        let b = (x.point.1 as i32 + j) as usize;
        let wall = map[a][b] == b'#';
        Loc {
            name: map[a][b],
            point: if wall {x.point} else {Point(a, b)},
            distance: if wall {
                100_000
            } else {
                x.distance + 1
            },
        }
    }

    fn next(&self, x: &Loc, map: &Map) -> Vec<Loc> {
        vec![
            self.one(x, 0, -1, map),
            self.one(x, 0, 1, map),
            self.one(x, -1, 0, map),
            self.one(x, 1, 0, map),
        ]
    }

    fn alg(&self, x: Loc, map: &Map) -> Loc {
        let mut heap = BinaryHeap::new();
        heap.push(x);
        let mut visited = HashSet::new();
        while let Some(x) = heap.pop() {
            if !visited.insert(x.point) {
                continue;
            }
            if x.name == b'S' {
                return x;
            }
            for y in self.next(&x, map) {
                heap.push(y);
            }
        }
        unreachable!()
    }

    fn parse(mut self, xs: Vec<Vec<u8>>) -> Self {
        let mut v = vec![];
        for s in xs {
            if s.is_empty() {
                self.map.push(std::mem::take(&mut v));
                v = vec![];
            } else {
                v.push(s);
            }
        }
        self
    }

    fn apply_one(&self, point: Point, map: &Map) -> usize {
        let c = self.alg(
            Loc {
                name: b'@',
                point,
                distance: 0,
            },
            map,
        );
        c.distance
    }

    fn apply(&self) {
        let mut result = 1;
        for map in &self.map {
            let (n, m) = (map.len(), map[0].len());
            let mut counter = 0; 
            for i in 0..n {
                for j in 0..m {
                    if map[i][j] == b'@' {
                        counter += self.apply_one(Point(i, j), map);
                    }
                }
            }
            result *= counter;
            println!("{}", counter);
        }
        println!("{}", result);
    }
}

fn main() {
    let xs: Vec<Vec<u8>> = io::stdin()
        .lock()
        .lines()
        .filter_map(|line| line.map(|s| s.trim().into()).ok())
        .collect();
    Magic::default().parse(xs).apply();
}
