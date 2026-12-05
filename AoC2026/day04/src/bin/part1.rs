trait WildStartsWith {
    fn wild_starts_with(&self, needle: &[u8]) -> bool;
}

impl WildStartsWith for [u8] {
    fn wild_starts_with(&self, needle: &[u8]) -> bool {
        let mut needle = needle.to_vec();
        for i in 0..self.len() {
            let j = i % needle.len();
            match (self[i], needle[j]) {
                (b'?', _) => {}
                (s, b'?') => {
                    needle[j] = s;
                }
                (c1, c2) => {
                    if c1 != c2 {
                        return false;
                    }
                }
            }
        }
        true
    }
}
fn find_shortest_subsequence(s: &str) -> usize {
    for i in 1..=s.len() {
        if s.as_bytes().wild_starts_with(&s.as_bytes()[..i]) {
            return i;
        }
    }
    unreachable!();
}

fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");

    let total: usize = input.lines().map(|l| find_shortest_subsequence(l)).sum();
    println!("{total}");
}
