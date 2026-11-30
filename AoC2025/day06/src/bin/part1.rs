fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");
    let mut lines: Vec<_> = input.lines().collect();
    let ops: Vec<_> = lines.pop().unwrap().split_whitespace().collect();

    let col_count = ops.len();
    let row_count = lines.len();

    let columns: Vec<Vec<u64>> = lines
        .iter()
        .map(|l| l.split_whitespace().map(|n| n.parse().unwrap()).collect())
        .collect();

    let mut total = 0;
    for c in 0..col_count {
        let mut op_total = 0;
        if ops[c] == "*" {
            op_total = 1;
            for r in 0..row_count {
                op_total *= columns[r][c];
            }
        } else {
            for r in 0..row_count {
                op_total += columns[r][c];
            }
        }
        total += op_total;
    }

    println!("{total}");
}
