fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");
    let mut lines: Vec<&str> = input.lines().collect();
    let ops = lines.pop().unwrap().as_bytes();
    let grid: Vec<_> = lines.iter().map(|l| l.as_bytes()).collect();

    let col_count = ops.len();
    let row_count = lines.len();

    let mut total = 0;

    let mut op_loc_span = Vec::new();
    let mut prev_op = None;
    let mut index = 0;

    for c in 0..col_count {
        if ops[c] == b'+' || ops[c] == b'*' {
            if let Some(op) = prev_op {
                op_loc_span.push((op, index, c - index - 1));
            }
            prev_op = Some(ops[c]);
            index = c;
        }
    }
    op_loc_span.push((prev_op.unwrap(), index, col_count - index));

    for (op, loc, span) in op_loc_span {
        let mut nums: Vec<u64> = Vec::new();
        for c in loc..loc + span {
            let mut num = String::new();
            for r in 0..row_count {
                num.push(grid[r][c] as char);
            }
            nums.push(num.trim().parse().unwrap());
        }

        if op == b'*' {
            total += nums.iter().product::<u64>();
        } else {
            total += nums.iter().sum::<u64>();
        }
    }

    println!("{total}");
}
