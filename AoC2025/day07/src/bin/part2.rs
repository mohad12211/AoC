use std::collections::HashMap;

fn paths_count(
    (r, c): (usize, usize),
    grid: &[Vec<char>],
    cache: &mut HashMap<(usize, usize), usize>,
) -> usize {
    if let Some(&result) = cache.get(&(r, c)) {
        return result;
    }
    let result = match grid.get(r + 1) {
        Some(row) if row[c] == '.' => paths_count((r + 1, c), grid, cache),
        Some(row) if row[c] == '^' => {
            paths_count((r + 1, c - 1), grid, cache) + paths_count((r + 1, c + 1), grid, cache)
        }
        None => 1,
        Some(_) => unreachable!("Invalid input char"),
    };

    cache.insert((r, c), result);
    result
}
fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");
    let grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
    let s = grid[0].iter().position(|&c| c == 'S').unwrap();
    let mut cache = HashMap::new();
    let total = paths_count((0usize, s), &grid, &mut cache);
    println!("{total}");
}
