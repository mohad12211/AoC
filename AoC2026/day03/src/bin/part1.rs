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
                for nc in c + 1..col_count {
                    if grid[r][nc] == '#' {
                        let s = Some(nc - c);
                        if let Some(s) = s
                            && grid
                                .get(r + s)
                                .is_some_and(|col| col.get(c).is_some_and(|&cell| cell == '#'))
                            && grid
                                .get(r + s)
                                .is_some_and(|col| col.get(c + s).is_some_and(|&cell| cell == '#'))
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
