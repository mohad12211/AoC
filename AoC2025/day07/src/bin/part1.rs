fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
    let col_count = grid[0].len();

    let s = grid[0].iter().position(|&c| c == 'S').unwrap();

    let mut beams = vec![false; col_count];
    beams[s] = true;

    let mut splits = 0;

    for row in grid.iter().skip(1) {
        let mut new_beams = vec![false; col_count];
        for (c, &p) in row.iter().enumerate() {
            if beams[c] {
                if p == '.' {
                    new_beams[c] = true;
                } else if p == '^' {
                    new_beams[c - 1] = true;
                    new_beams[c + 1] = true;
                    splits += 1;
                }
            }
        }
        beams = new_beams;
    }

    println!("{splits}");
}
