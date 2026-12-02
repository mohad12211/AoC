use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn distance_to(&self, p2: &Point) -> i64 {
        (self.x - p2.x).pow(2) + (self.y - p2.y).pow(2) + (self.z - p2.z).pow(2)
    }
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nums = s.split(',');
        Ok(Point {
            x: nums.next().unwrap().parse().unwrap(),
            y: nums.next().unwrap().parse().unwrap(),
            z: nums.next().unwrap().parse().unwrap(),
        })
    }
}

fn visit(p: usize, adj: &mut HashMap<usize, HashSet<usize>>) -> usize {
    let mut visited = HashSet::new();
    let mut queue = vec![p];
    while let Some(p) = queue.pop() {
        visited.insert(p);
        if let Some(v) = adj.get_mut(&p) {
            queue.extend(v.iter());
        }
        adj.remove(&p);
    }
    visited.len()
}
fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let junctions: Vec<Point> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::with_capacity(junctions.len());
    let n = 1000;

    let mut distances = Vec::new();

    for i in 0..junctions.len() {
        for j in i + 1..junctions.len() {
            distances.push((i, j, junctions[i].distance_to(&junctions[j])));
        }
    }

    distances.sort_unstable_by(|(_, _, l1), (_, _, l2)| l2.cmp(l1));

    for _ in 0..n {
        let (min_p1, min_p2, _) = distances.pop().unwrap();

        adj.entry(min_p1)
            .and_modify(|v| {
                v.insert(min_p2);
            })
            .or_insert_with(|| {
                let mut set = HashSet::new();
                set.insert(min_p2);
                set
            });
        adj.entry(min_p2)
            .and_modify(|v| {
                v.insert(min_p1);
            })
            .or_insert_with(|| {
                let mut set = HashSet::new();
                set.insert(min_p1);
                set
            });
    }

    let mut lens = Vec::new();
    while let Some(p) = adj.keys().next() {
        lens.push(visit(*p, &mut adj));
    }
    lens.sort_unstable();
    println!("{}", lens.iter().rev().take(3).product::<usize>());

    // println!("{:?}", circuits.iter().map(|v| v.len()).collect::<Vec<_>>());
}
