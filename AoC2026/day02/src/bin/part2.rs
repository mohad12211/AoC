fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let mut map = [0; 26];

    for c in input.trim().bytes() {
        map[(c - b'a') as usize] += 1;
    }

    let pattern = "roygbv";
    let pattern_len = pattern.len() as i64;
    let mut distance = 0;
    let mut pos = 0;

    for _ in 0..input.trim().len() {
        let (i, _) = map
            .iter()
            .enumerate()
            .filter(|(_, c)| **c > 0)
            .max_by_key(|(i, _)| {
                let next = pattern.find((*i as u8 + b'a') as char).unwrap() as i64;
                let mut ds = next - pos;
                if ds <= 0 {
                    ds += pattern_len;
                }
                ds
            })
            .unwrap();
        map[i] -= 1;
        let next = pattern.find((i as u8 + b'a') as char).unwrap() as i64;
        let mut ds = next - pos;
        if ds <= 0 {
            ds += pattern_len;
        }
        distance += ds;
        pos = next;
    }

    println!("{distance}");
}
