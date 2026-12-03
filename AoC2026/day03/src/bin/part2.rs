fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
    let row_count = grid.len();
    let col_count = grid[0].len();

    let mut squares = 0;

    for r in 0..row_count {
        for c in 0..col_count {
            if grid[r][c] == '#' {
                for ds in 1..col_count {
                    for dr in 0..ds {
                        let dc = ds - dr;
                        if grid
                            .get(r + dr)
                            .is_some_and(|col| col.get(c + dc).is_some_and(|&cell| cell == '#'))
                            && grid.get(r + dr + dc).is_some_and(|col| {
                                c + dc >= dr
                                    && col.get(c + dc - dr).is_some_and(|&cell| cell == '#')
                            })
                            && grid.get(r + dc).is_some_and(|col| {
                                c >= dr && col.get(c - dr).is_some_and(|&cell| cell == '#')
                            })
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{squares}");
}
