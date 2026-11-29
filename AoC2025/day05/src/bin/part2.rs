fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let (ranges, _) = input.trim().split_once("\n\n").unwrap();
    let mut ranges: Vec<_> = ranges
        .lines()
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            a.parse::<u64>().unwrap()..=b.parse().unwrap()
        })
        .collect();

    let mut has_optimized = true;
    while has_optimized {
        has_optimized = false;
        'start: for i in 0..ranges.len() {
            for j in i + 1..ranges.len() {
                let x = &ranges[i];
                let y = &ranges[j];
                if x.start() <= y.end() && x.end() >= y.start() {
                    ranges.push(*x.start().min(y.start())..=*y.end().max(x.end()));
                    ranges.swap_remove(j);
                    ranges.swap_remove(i);
                    has_optimized = true;
                    break 'start;
                }
            }
        }
    }

    println!("{}", ranges.into_iter().map(Iterator::count).sum::<usize>());
}
