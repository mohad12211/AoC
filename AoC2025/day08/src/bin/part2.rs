use std::str::FromStr;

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

fn visit(p: usize, adj: &Vec<Vec<usize>>, len: usize) -> usize {
    let mut visited = vec![false; len];
    let mut queue = vec![p];
    let mut visited_count = 0;
    while let Some(p) = queue.pop() {
        if visited[p] {
            continue;
        }
        visited[p] = true;
        visited_count += 1;
        queue.extend(adj[p].iter());
    }
    visited_count
}
fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let junctions: Vec<Point> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); junctions.len()];

    let mut distances = Vec::new();

    for i in 0..junctions.len() {
        for j in i + 1..junctions.len() {
            distances.push((i, j, junctions[i].distance_to(&junctions[j])));
        }
    }

    distances.sort_unstable_by(|(_, _, l1), (_, _, l2)| l2.cmp(l1));

    loop {
        let (min_p1, min_p2, _) = distances.pop().unwrap();

        adj[min_p1].push(min_p2);
        adj[min_p2].push(min_p1);
        if visit(0, &adj, junctions.len()) == junctions.len() {
            println!("{}", junctions[min_p1].x * junctions[min_p2].x);
            break;
        }
    }
}
