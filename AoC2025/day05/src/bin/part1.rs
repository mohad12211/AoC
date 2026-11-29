fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let (ranges, ids) = input.trim().split_once("\n\n").unwrap();
    let ranges: Vec<_> = ranges
        .lines()
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            a.parse::<u64>().unwrap()..=b.parse().unwrap()
        })
        .collect();
    let ids: Vec<u64> = ids.lines().map(|l| l.parse().unwrap()).collect();

    let mut fresh = 0;

    for id in ids {
        for range in &ranges {
            if range.contains(&id) {
                fresh += 1;
                break;
            }
        }
    }

    println!("{fresh}");
}
