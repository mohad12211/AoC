fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let pattern = "roygbv";
    let pattern_len = pattern.len() as i64;
    let mut pos = 0;
    let mut distance = 0;
    for next in input.trim().chars() {
        let next = pattern.find(next).unwrap() as i64;
        let mut ds = next - pos;
        if ds <= 0 {
            ds += pattern_len;
        }
        distance += ds;
        pos = next;
    }

    println!("{distance}");
}
