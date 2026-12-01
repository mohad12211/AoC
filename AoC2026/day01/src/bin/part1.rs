use std::collections::HashMap;

fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let list: Vec<u64> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut map = HashMap::new();

    for n in list {
        map.entry(n).and_modify(|c| *c += 1).or_insert(1u64);
    }
    let mut list: Vec<_> = map.into_iter().collect();
    list.sort_unstable_by_key(|&(_, c)| c);
    let total: u64 = list.iter().rev().take(3).map(|&(n, _)| n).product();

    println!("{total}");
}
