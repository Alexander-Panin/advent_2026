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
    prev: Point,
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
        Loc {
            name: map[a][b],
            point: Point(a, b),
            prev: x.point,
            distance: if map[a][b] == b'#' {
                9_999_999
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

    fn alg(&self, x: Loc, map: &Map) -> (Vec<Vec<Point>>, Loc) {
        let mut heap = BinaryHeap::new();
        heap.push(x);
        let (n, m) = (map.len(), map[0].len());
        let mut prev_map: Vec<Vec<Point>> = vec![vec![Point(0, 0); m]; n];
        let mut visited = HashSet::new();
        while let Some(x) = heap.pop() {
            if !visited.insert(x.point) {
                continue;
            }
            prev_map[x.point.0][x.point.1] = x.prev;
            if x.name == b'S' {
                return (prev_map, x);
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
        let (map, c) = self.alg(
            Loc {
                name: b'@',
                point,
                prev: point,
                distance: 0,
            },
            map,
        );
        let mut p = c.point;
        let mut counter = 0;
        while p.0 != point.0 || p.1 != point.1 {
            // println!("{:?}", p);
            p = map[p.0][p.1];
            counter += 1;
        }
        // println!("{}", counter);
        counter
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
