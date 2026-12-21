use proconio::input;
use std::collections::HashMap;

fn main() {
    input! {
        n: usize,
        s: [String; n],
    }

    let mut map = HashMap::new();

    for a in s {
        let a = a.to_ascii_lowercase();

        *map.entry(a).or_insert(0) += 1;
    }

    let ans = map.values().max().unwrap();

    println!("{ans}");
}
//0291_abc471_B